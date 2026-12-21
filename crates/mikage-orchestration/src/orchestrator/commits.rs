use super::*;

impl Orchestrator {
  const WRITE_TIMEOUT: Duration = Duration::from_secs(60);

  async fn commit_message(
    &self,
    id: ThreadId,
    thread: &Thread,
  ) -> Result<String> {
    self.phase(id, CommitPhase::Generating)?;

    Repository::stage(&thread.worktree).await?;

    let (files, patch) = Repository::staged(&thread.worktree).await?;

    let prompt = CommitPrompt {
      branch: thread.branch.as_deref(),
      files: &files,
      patch: patch.as_deref(),
      subject_len: Reply::SUBJECT_LEN,
    }
    .render();

    let message = match self.write(thread, prompt).await {
      Ok(reply) => Reply(&reply).commit_message(),
      Err(error) => {
        eprintln!(
          "error: failed to generate a commit message for thread `{id}`: \
           {}",
          ErrorChain(&error)
        );
        thread.title.clone()
      }
    };

    self.phase(id, CommitPhase::Committing)?;

    Ok(message)
  }

  pub(super) async fn commit_worktree(
    &self,
    id: ThreadId,
    thread: &Thread,
    message: Option<&str>,
    pr: bool,
    push: bool,
  ) -> Result<Vec<Event>> {
    let worktree = &thread.worktree;

    let remote = Repository::discover(worktree).await?.remote().await?;

    let program = self.0.gh.lock().unwrap().clone();

    let github = GitHub {
      program: &program,
      worktree,
    };

    if pr {
      let remote = remote
        .as_deref()
        .context(error::PullRequestNoRemote { id })?;

      github
        .check(remote, &Repository::url(worktree, remote).await?)
        .await?;
    }

    let dirty = Repository::dirty(worktree).await?;

    ensure! {
      dirty || pr,
      error::NothingToCommit { path: worktree },
    }

    let commit = if dirty {
      let message = match message {
        Some(message) => message.to_owned(),
        None => self.commit_message(id, thread).await?,
      };

      Repository::commit(worktree, &message).await?
    } else {
      Repository::head(worktree).await?
    };

    if !push {
      return Ok(vec![Event::WorktreeCommitted {
        commit,
        pushed: false,
        thread: id,
      }]);
    }

    let pushed = async {
      let remote = remote.context(error::NoRemote { id })?;

      self.phase(id, CommitPhase::Pushing)?;

      Repository::push(worktree, &remote).await?;

      if pr {
        self.pull_request(id, thread, &github).await.map(Some)
      } else {
        Ok(None)
      }
    }
    .await;

    Ok(match pushed {
      Ok(pull_request) => pull_request
        .map(|pull_request| Event::PullRequestOpened {
          pull_request,
          thread: id,
        })
        .into_iter()
        .chain([Event::WorktreeCommitted {
          commit,
          pushed: true,
          thread: id,
        }])
        .collect(),
      Err(error) => vec![Event::WorktreeCommitFailed {
        commit: Some(commit),
        message: error.to_string(),
        thread: id,
      }],
    })
  }

  fn phase(&self, thread: ThreadId, phase: CommitPhase) -> Result {
    self.append(Event::WorktreeCommitPhase { phase, thread })
  }

  fn prompts(&self, id: ThreadId) -> String {
    self
      .0
      .state
      .borrow()
      .runs()
      .values()
      .filter(|run| run.thread == id)
      .map(|run| format!("USER: {}", run.prompt))
      .collect::<Vec<String>>()
      .join("\n\n")
  }

  async fn pull_request(
    &self,
    id: ThreadId,
    thread: &Thread,
    github: &GitHub<'_>,
  ) -> Result<PullRequest> {
    if let Some(pull_request) = github.existing().await? {
      return Ok(pull_request);
    }

    self.phase(id, CommitPhase::Describing)?;

    let base = github.default_branch().await?;

    let (commits, stat, patch) = Repository::summary(
      &thread.worktree,
      thread.base.as_deref().unwrap_or("HEAD"),
    )
    .await?;

    let prompt = PullRequestPrompt {
      base: &base,
      commits: &commits,
      head: thread.branch.as_deref().unwrap_or("HEAD"),
      patch: patch.as_deref(),
      stat: &stat,
      thread: &self.prompts(id),
    }
    .render();

    let content = match self.write(thread, prompt).await {
      Ok(reply) => Reply(&reply).pull_request(),
      Err(error) => {
        eprintln!(
          "error: failed to generate a pull request for thread `{id}`: \
           {}",
          ErrorChain(&error)
        );
        None
      }
    };

    self.phase(id, CommitPhase::Opening)?;

    github.create(content).await
  }

  async fn write(&self, thread: &Thread, prompt: String) -> Result<String> {
    let (harness, generation) = {
      let state = self.0.state.borrow();

      let harness = self
        .generator(&state, thread)
        .context(error::GeneratorMissing)?;

      let generation = Generation {
        model: state
          .settings()
          .text_model(Some(thread.project), &harness.name),
        prompt,
        timeout: Self::WRITE_TIMEOUT,
      };

      (harness, generation)
    };

    Ok(self.0.driver.generate(&harness, generation).await?)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::CommitState};

  fn git(dir: &Utf8Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
      .arg("-C")
      .arg(dir)
      .args(args)
      .output()
      .unwrap();

    assert!(output.status.success(), "{output:?}");

    String::from_utf8(output.stdout)
      .unwrap()
      .trim_end()
      .to_owned()
  }

  async fn open(fixture: &Fixture, title: &str) -> (ThreadId, Thread) {
    for (key, value) in [
      ("user.name", "foo"),
      ("user.email", "foo@bar"),
      ("commit.gpgsign", "false"),
    ] {
      git(&fixture.repository, &["config", key, value]);
    }

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let id = orchestrator
      .create_thread(CommandId::generate(), project, title, None)
      .await
      .unwrap();

    let thread = fixture
      .wait(|state| !state.threads()[&id].worktree_state.pending())
      .await
      .threads()[&id]
      .clone();

    (id, thread)
  }

  fn phases(fixture: &Fixture) -> Vec<CommitPhase> {
    fixture
      .orchestrator
      .subscribe(0)
      .unwrap()
      .records
      .into_iter()
      .filter_map(|record| match record.event {
        Event::WorktreeCommitPhase { phase, .. } => Some(phase),
        _ => None,
      })
      .collect()
  }

  async fn settled(
    fixture: &Fixture,
    id: ThreadId,
    command: Command,
  ) -> Thread {
    fixture.orchestrator.execute(None, command).await.unwrap();

    fixture
      .wait(|state| {
        !matches!(
          state.threads()[&id].commit,
          Some(CommitState::Committing { .. })
        )
      })
      .await
      .threads()[&id]
      .clone()
  }

  #[tokio::test]
  async fn commit_message() {
    let fixture = Fixture::default();

    let (id, thread) = open(&fixture, "bar").await;

    let commit = |path: &'static str, contents: &'static str| {
      std::fs::write(thread.worktree.join(path), contents).unwrap();

      settled(
        &fixture,
        id,
        Command::Commit {
          message: None,
          push: false,
          thread: id,
        },
      )
    };

    commit("foo", "fail\n").await;

    assert_eq!(git(&thread.worktree, &["log", "-1", "--format=%B"]), "bar");

    commit("bar", "baz\n").await;

    assert_eq!(
      git(&thread.worktree, &["log", "-1", "--format=%B"]),
      "Foo bar\n\n- baz",
    );

    assert_eq!(
      phases(&fixture),
      [
        CommitPhase::Generating,
        CommitPhase::Committing,
        CommitPhase::Generating,
        CommitPhase::Committing,
      ],
    );
  }

  #[tokio::test]
  async fn pull_request() {
    let fixture = Fixture::default();

    fixture.orchestrator.use_gh(
      Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fake-gh.sh"),
    );

    let (local, _) = open(&fixture, "foo").await;

    let open_pull_request = |thread| Command::OpenPullRequest {
      message: None,
      thread,
    };

    assert_eq!(
      fixture
        .orchestrator
        .execute(None, open_pull_request(local))
        .await
        .unwrap_err()
        .to_string(),
      r#"Add an "origin" remote before creating a pull request."#,
    );

    let repository = &fixture.repository;

    let remote = repository.with_file_name("remote");

    git(
      repository.parent().unwrap(),
      &["init", "-q", "--bare", "remote"],
    );

    git(
      repository,
      &["remote", "add", "origin", "https://github.com/foo/bar.git"],
    );

    git(
      repository,
      &["config", "remote.origin.pushurl", remote.as_str()],
    );

    let (id, thread) = open(&fixture, "bar").await;

    std::fs::write(thread.worktree.join("foo"), "bar\n").unwrap();

    fixture
      .orchestrator
      .execute(
        None,
        Command::Send {
          attachments: Vec::new(),
          harness: Some("foo".parse().unwrap()),
          interrupt: false,
          text: "baz".parse().unwrap(),
          thread: id,
        },
      )
      .await
      .unwrap();

    let pull_request = PullRequest {
      number: 1,
      title: "Foo bar".into(),
      url: "https://github.com/foo/bar/pull/1".into(),
    };

    for _ in 0..2 {
      let thread = settled(&fixture, id, open_pull_request(id)).await;

      assert_eq!(thread.pull_request, Some(pull_request.clone()));

      assert_eq!(
        thread.commit,
        Some(CommitState::Committed {
          commit: git(&thread.worktree, &["rev-parse", "HEAD"]),
          pushed: true,
        }),
      );
    }

    assert_eq!(
      git(
        &remote,
        &["log", "-1", "--format=%s", &format!("mikage/{id}")]
      ),
      "Foo bar",
    );

    assert_eq!(
      std::fs::read_to_string(repository.join(".git/gh.log")).unwrap(),
      indoc::indoc! {"
        auth status --hostname github.com
        pr view --json number,state,title,url
        repo view --json defaultBranchRef --jq .defaultBranchRef.name
        pr create --title Foo bar --body ## Summary
        - USER: baz
        -  1 file changed, 1 insertion(+)
        - +bar
        pr view --json number,state,title,url
        auth status --hostname github.com
        pr view --json number,state,title,url
      "},
    );

    assert_eq!(
      phases(&fixture),
      [
        CommitPhase::Generating,
        CommitPhase::Committing,
        CommitPhase::Pushing,
        CommitPhase::Describing,
        CommitPhase::Opening,
        CommitPhase::Pushing,
      ],
    );

    for (url, gh, expected) in [
      (
        "https://github.example.com/foo/bar",
        "../../tests/fake-gh.sh",
        "GitHub is not authenticated on this server. Sign in or configure \
         credentials using the `gh` tool on the server host to enable \
         change request features.",
      ),
      (
        "https://gitlab.com/foo/bar",
        "../../tests/fake-gh.sh",
        "Remote `origin` (`https://gitlab.com/foo/bar`) is not on GitHub. \
         No pull request was opened.",
      ),
      (
        "https://github.com/foo/bar",
        "missing",
        "GitHub is not available on this server: Install the GitHub \
         command-line tool (`gh`) via https://cli.github.com/ or your \
         package manager (for example `brew install gh`).",
      ),
    ] {
      git(repository, &["remote", "set-url", "origin", url]);

      fixture
        .orchestrator
        .use_gh(Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join(gh));

      assert_eq!(
        settled(&fixture, id, open_pull_request(id)).await.commit,
        Some(CommitState::Failed {
          message: expected.into(),
        }),
      );
    }
  }
}

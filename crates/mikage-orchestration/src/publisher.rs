use super::*;

pub(crate) struct Publisher {
  gh: Mutex<Gh>,
  harnesses: Arc<Harnesses>,
  log: Arc<Log>,
  timing: Timing,
  worktrees: Arc<Worktrees>,
}

impl Publisher {
  pub(crate) fn commit_changes(
    &self,
    command: CommandId,
    thread: ThreadId,
    branch: Option<&BranchName>,
    files: Option<&[String]>,
    message: Option<&str>,
    publish: Publish,
  ) -> Result {
    let message = message
      .map(str::trim)
      .filter(|message| !message.is_empty())
      .map(str::to_owned);

    ensure! {
      publish != Publish::Commit
        || files.is_none_or(|files| !files.is_empty()),
      error::NoFilesChosen,
    }

    self.log.commit(|state| {
      let current = state.thread(thread)?;

      ensure! {
        publish != Publish::PullRequest || current.remote.is_some(),
        error::PullRequestNoRemote { id: thread },
      }

      ensure! {
        publish != Publish::PullRequest || current.branch.is_some(),
        error::PullRequestDetached { id: thread },
      }

      ensure! {
        publish == Publish::Commit || current.remote.is_some(),
        error::NoRemote { id: thread },
      }

      let effect = Effect::Commit {
        branch: branch.map(BranchName::to_string),
        files: files.map(<[String]>::to_vec),
        message: message.clone(),
        publish,
        thread,
      };

      Ok(
        Commit::new()
          .effect(effect.enqueue(command))
          .event(Event::WorktreeCommitting {
            message,
            publish,
            thread,
          })
          .receipt(command, &Response::Done),
      )
    })
  }

  async fn commit_message(
    &self,
    id: ThreadId,
    thread: &Thread,
    lease: &Lease,
    files: Option<&[String]>,
  ) -> Result<String> {
    self.phase(id, CommitPhase::Generating)?;

    let (files, patch) = Repository::staged(lease, files).await?;

    let prompt = CommitPrompt {
      branch: thread.branch.as_deref(),
      files: &files,
      patch: patch.as_deref(),
      subject_len: Reply::SUBJECT_LEN,
    }
    .render();

    let message = self
      .harnesses
      .write(thread, prompt)
      .await
      .report(format_args!("generate a commit message for thread `{id}`"))
      .map_or_else(
        || thread.title.clone(),
        |reply| Reply(&reply).commit_message(),
      );

    Ok(message)
  }

  pub(crate) async fn commit_worktree(
    &self,
    id: ThreadId,
    thread: &Thread,
    agreed: Option<&str>,
    files: Option<&[String]>,
    message: Option<&str>,
    publish: Publish,
  ) -> Result<Vec<Event>> {
    let lease = self.worktrees.lease(id).await?;

    let worktree = &thread.worktree;

    let checkout = self.log.read().in_checkout(id);

    let branch = Self::landing(worktree, checkout, agreed, publish).await?;

    let thread = &Thread {
      branch: branch.clone(),
      ..thread.clone()
    };

    let landing = branch.as_deref().filter(|_| checkout);

    let repository = Repository::open(worktree).await?;

    let remote = match landing {
      Some(branch) => repository.remote_of(branch).await?,
      None => repository.remote().await?,
    };

    let gh = self.gh.lock().unwrap().clone();

    let github = GitHub {
      gh: &gh,
      timeout: self.timing.network,
      worktree,
    };

    if publish == Publish::PullRequest {
      let remote = remote
        .as_deref()
        .context(error::PullRequestNoRemote { id })?;

      github
        .check(remote, &Repository::url(worktree, remote).await?)
        .await?;
    }

    let made = match &thread.commit {
      Some(CommitState::Committing { phase }) => match phase {
        CommitPhase::Generating
        | CommitPhase::Pulling
        | CommitPhase::Queued => false,
        CommitPhase::Committing
        | CommitPhase::Describing
        | CommitPhase::Opening
        | CommitPhase::Pushing => true,
      },
      Some(CommitState::Committed { .. } | CommitState::Failed { .. })
      | None => false,
    };

    let dirty = !files.is_some_and(<[String]>::is_empty)
      && Repository::dirty(worktree, files.filter(|_| made)).await?;

    ensure! {
      dirty || made || publish != Publish::Commit,
      error::NothingToCommit { path: worktree },
    }

    let commit = if dirty {
      let message = match message {
        Some(message) => message.to_owned(),
        None => self.commit_message(id, thread, &lease, files).await?,
      };

      if let Some(branch) = &branch {
        Self::landing(worktree, checkout, Some(branch), publish).await?;
      }

      self.phase(id, CommitPhase::Committing)?;

      Repository::commit(&lease, &message, files).await?
    } else {
      Repository::head(worktree).await?
    };

    drop(lease);

    if publish == Publish::Commit {
      return Ok(vec![Event::WorktreeCommitted {
        commit,
        pushed: false,
        thread: id,
      }]);
    }

    let pushed = async {
      let remote = remote.context(error::NoRemote { id })?;

      self.phase(id, CommitPhase::Pushing)?;

      Repository::push(worktree, &remote, landing, self.timing.network).await?;

      if publish == Publish::PullRequest {
        self
          .pull_request(id, thread, landing.and(Some(&remote)), &github)
          .await
          .map(Some)
      } else {
        self.sync_pull_request(id).await;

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
        message: ErrorChain(&error).to_string(),
        thread: id,
      }],
    })
  }

  async fn landing(
    worktree: &Utf8Path,
    checkout: bool,
    agreed: Option<&str>,
    publish: Publish,
  ) -> Result<Option<String>> {
    if checkout && let Some(operation) = Repository::operation(worktree).await?
    {
      return error::CheckoutInProgress {
        operation,
        path: worktree,
      }
      .fail();
    }

    let branch = Repository::branch(worktree).await?;

    if let Some(agreed) = agreed {
      ensure! {
        branch.as_deref() == Some(agreed),
        error::BranchMoved { branch: agreed, path: worktree },
      }
    }

    let Some(current) = &branch else {
      ensure!(!checkout, error::CheckoutDetached { path: worktree });
      return Ok(None);
    };

    if Repository::open(worktree).await?.trunk().await?.as_ref()
      == Some(current)
    {
      ensure! {
        publish != Publish::PullRequest,
        error::PullRequestDefault { branch: current },
      }

      ensure! {
        agreed.is_some(),
        error::BranchDefault { branch: current, path: worktree },
      }
    }

    Ok(branch)
  }

  pub(crate) fn new(
    harnesses: Arc<Harnesses>,
    log: Arc<Log>,
    timing: Timing,
    worktrees: Arc<Worktrees>,
  ) -> Self {
    Self {
      gh: Mutex::new(Gh::program("gh")),
      harnesses,
      log,
      timing,
      worktrees,
    }
  }

  fn phase(&self, thread: ThreadId, phase: CommitPhase) -> Result {
    self
      .log
      .append(Event::WorktreeCommitPhase { phase, thread })
  }

  fn prompts(&self, id: ThreadId) -> String {
    self
      .log
      .read()
      .runs_of(id)
      .filter(|(_, run)| run.origin != Origin::Harness)
      .map(|(_, run)| format!("USER: {}", run.prompt))
      .collect::<Vec<String>>()
      .join("\n\n")
  }

  async fn pull_request(
    &self,
    id: ThreadId,
    thread: &Thread,
    remote: Option<&String>,
    github: &GitHub<'_>,
  ) -> Result<PullRequest> {
    if let Some(pull_request) = github.existing().await? {
      return Ok(pull_request);
    }

    self.phase(id, CommitPhase::Describing)?;

    let base = github.default_branch().await?;

    let shared = match remote {
      Some(remote) => {
        Repository::merge_base(&thread.worktree, &format!("{remote}/{base}"))
          .await
          .ok()
      }
      None => None,
    };

    let from = shared.as_deref().or(thread.base.as_deref());

    let (commits, stat, patch) =
      Repository::summary(&thread.worktree, from.unwrap_or("HEAD")).await?;

    let prompt = PullRequestPrompt {
      base: &base,
      commits: &commits,
      head: thread.branch.as_deref().unwrap_or("HEAD"),
      patch: patch.as_deref(),
      stat: &stat,
      thread: &self.prompts(id),
    }
    .render();

    let content = self
      .harnesses
      .write(thread, prompt)
      .await
      .report(format_args!("generate a pull request for thread `{id}`"))
      .and_then(|reply| Reply(&reply).pull_request());

    self.phase(id, CommitPhase::Opening)?;

    github.create(content).await
  }

  async fn pull_request_status(&self, id: ThreadId) -> Result {
    let Thread {
      pull_request,
      worktree,
      ..
    } = self.log.thread(id)?;

    let Some(pull_request) = pull_request else {
      return Ok(());
    };

    if !worktree.exists() {
      return Ok(());
    }

    let gh = self.gh.lock().unwrap().clone();

    let github = GitHub {
      gh: &gh,
      timeout: self.timing.fetch,
      worktree: &worktree,
    };

    let status = github.status(&pull_request.url).await?;

    self.log.commit(|state| {
      let changed =
        state
          .thread(id)?
          .pull_request
          .as_ref()
          .is_some_and(|current| {
            current.url == pull_request.url && current.status != Some(status)
          });

      Ok(Commit::new().events(
        changed.then_some(Event::PullRequestChanged { status, thread: id }),
      ))
    })
  }

  async fn pull_worktree(&self, id: ThreadId, worktree: &Utf8Path) -> Result {
    self.log.read().pull_clear(id)?;

    let lease = self.worktrees.lease(id).await?;

    ensure! {
      !Repository::dirty(worktree, None).await?,
      error::PullUncommitted,
    }

    Repository::tracking(worktree)
      .await?
      .context(error::NoUpstream)?;

    self.phase(id, CommitPhase::Pulling)?;

    self
      .worktrees
      .fetch(&Repository::open(worktree).await?, "HEAD")
      .await?;

    let upstream = Repository::tracking(worktree)
      .await?
      .context(error::NoUpstream)?;

    ensure!(!upstream.diverged(), error::PullDiverged);

    if upstream.behind > 0 {
      Repository::fast_forward(worktree).await?;
    }

    drop(lease);

    Ok(())
  }

  async fn push_worktree(
    &self,
    id: ThreadId,
    worktree: &Utf8Path,
    agreed: Option<&str>,
  ) -> Result {
    let checkout = self.log.read().in_checkout(id);

    let branch =
      Self::landing(worktree, checkout, agreed, Publish::Push).await?;

    let landing = branch.as_deref().filter(|_| checkout);

    let repository = Repository::open(worktree).await?;

    let remote = match landing {
      Some(branch) => repository.remote_of(branch).await?,
      None => repository.remote().await?,
    }
    .context(error::NoRemote { id })?;

    self.phase(id, CommitPhase::Pushing)?;

    Repository::push(worktree, &remote, landing, self.timing.network).await?;

    self.sync_pull_request(id).await;

    Ok(())
  }

  pub(crate) async fn switch_branch(
    &self,
    id: ThreadId,
    branch: &BranchName,
    create: bool,
  ) -> Result {
    self.log.read().switchable(id)?;

    let lease = self.worktrees.lease(id).await?;

    self.log.read().switchable(id)?;

    let switched = Repository::switch(&lease, branch, create).await;

    drop(lease);

    let refreshed = if switched.is_ok() && !create {
      self.worktrees.switched(id).await
    } else {
      self.worktrees.refresh(id).await.map(drop)
    };

    switched?;

    refreshed
  }

  pub(crate) fn sync_changes(
    &self,
    command: CommandId,
    thread: ThreadId,
    branch: Option<BranchName>,
    sync: SyncKind,
  ) -> Result {
    self.log.commit(|state| {
      let current = state.thread(thread)?;

      match sync {
        SyncKind::Pull => state.pullable(thread)?,
        SyncKind::Push => ensure! {
          current.remote.is_some(),
          error::NoRemote { id: thread },
        },
      }

      let effect = Effect::Sync {
        branch: branch.map(|branch| branch.to_string()),
        sync,
        thread,
      };

      Ok(
        Commit::new()
          .effect(effect.enqueue(command))
          .event(Event::WorktreeSyncing { sync, thread })
          .receipt(command, &Response::Done),
      )
    })
  }

  pub(crate) async fn sync_pull_request(&self, id: ThreadId) {
    match self.pull_request_status(id).await {
      Err(
        Error::CommandStatus { .. }
        | Error::GitHubMissing { .. }
        | Error::Timeout { .. },
      ) => {}
      result => {
        result.report(format_args!("read the pull request of thread `{id}`"));
      }
    }
  }

  pub(crate) async fn sync_pull_requests(self: Arc<Self>) {
    let mut interval = tokio::time::interval(self.timing.pull_requests);

    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
      interval.tick().await;

      let threads = self
        .log
        .read()
        .threads()
        .iter()
        .filter(|(_, thread)| {
          thread.is_open()
            && thread
              .pull_request
              .as_ref()
              .is_some_and(PullRequest::watched)
        })
        .map(|(id, _)| *id)
        .collect::<Vec<ThreadId>>();

      for thread in threads {
        self.sync_pull_request(thread).await;
      }
    }
  }

  pub(crate) async fn sync_worktree(
    &self,
    id: ThreadId,
    worktree: &Utf8Path,
    agreed: Option<&str>,
    sync: SyncKind,
  ) -> Result<Vec<Event>> {
    let synced = match sync {
      SyncKind::Pull => self.pull_worktree(id, worktree).await,
      SyncKind::Push => self.push_worktree(id, worktree, agreed).await,
    };

    let refreshed = self.worktrees.refresh(id).await;

    synced?;

    refreshed?;

    let pushed = Repository::tracking(worktree)
      .await?
      .is_some_and(|upstream| upstream.ahead == 0);

    Ok(vec![Event::WorktreeSynced {
      commit: Repository::head(worktree).await?,
      pushed,
      thread: id,
    }])
  }

  #[cfg(test)]
  pub(crate) fn use_gh(&self, gh: Gh) {
    *self.gh.lock().unwrap() = gh;
  }
}

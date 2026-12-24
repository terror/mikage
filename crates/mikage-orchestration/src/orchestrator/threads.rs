use super::*;

impl Orchestrator {
  const HEAD: &str = "HEAD";

  const MAX_FORKS: usize = 4;

  fn adding(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Enqueue> {
    let add = Effect::AddWorktree {
      request: state.thread(thread)?.request.clone(),
      thread,
    };

    Ok(add.enqueue(command))
  }

  pub(crate) async fn close_thread(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    let thread = self.log().thread(id)?;

    self.cancel_queued(id)?;

    if let Some(run) = self.active(id) {
      self.cancel(run).await.ok();

      tokio::time::timeout(
        self.0.timing.stop,
        self.log().until(|state| {
          state
            .runs()
            .get(&run)
            .is_none_or(|run| run.state != RunState::Running)
        }),
      )
      .await
      .ok();
    }

    self
      .end_threads(
        |_| vec![id],
        |state, _| {
          let kept = state.in_checkout(id)
            || Worktrees::shared(state, id, &thread.worktree);

          let remove = (!kept)
            .then(|| Effect::RemoveWorktree { thread: id }.enqueue(command));

          Commit::new()
            .effects(remove)
            .event(Event::ThreadClosed { id })
        },
      )
      .await
  }

  pub fn close_thread_after_turn(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    self.log().commit(|state| {
      state.thread(id)?;

      let close = Effect::CloseThread { thread: id };

      Ok(Commit::new().effect(close.enqueue(command)))
    })
  }

  pub async fn create_thread(
    &self,
    command: CommandId,
    project: ProjectId,
    title: &str,
    placement: Placement,
  ) -> Result<ThreadId> {
    let root = self.log().project(project)?.root;

    let (base, checkout) = match placement {
      Placement::Checkout => {
        ensure! {
          self.log().read().scratch() != Some(project),
          error::CheckoutScratch,
        }

        Repository::open(&root).await?;

        ensure! {
          Repository::head(&root).await.is_ok(),
          error::RepositoryEmpty { path: root },
        }

        (None, Some(root))
      }
      Placement::Worktree { base: Some(base) } => {
        let commit = Repository::open(&root).await?.resolve(&base).await?;

        (Some((base, commit)), None)
      }
      Placement::Worktree { base: None } => (None, None),
    };

    self.log().decide(|state| {
      let (id, commit) =
        self.thread_created(state, command, project, title, base, checkout);

      Ok((
        id,
        commit.receipt(command, &Response::ThreadCreated { thread: id }),
      ))
    })
  }

  pub(super) async fn delete_thread(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    let thread = self.log().thread(id)?;

    ensure! {
      self.active(id).is_none(),
      error::ThreadRunning { id },
    }

    let root = self.log().project(thread.project)?.root;

    self
      .end_threads(
        |_| vec![id],
        |_, _| {
          let delete = Effect::DeleteWorktree {
            root: root.clone(),
            thread: id,
            worktree: thread.worktree.clone(),
          };

          Commit::new()
            .effect(delete.enqueue(command))
            .event(Event::ThreadDeleted { id })
        },
      )
      .await
  }

  pub(super) async fn end_threads(
    &self,
    threads: impl Fn(&State) -> Vec<ThreadId>,
    build: impl Fn(&State, &[ThreadId]) -> Commit,
  ) -> Result {
    loop {
      let mut running = Vec::new();

      self.log().commit(|state| {
        let threads = threads(state);

        running.extend(
          threads
            .iter()
            .flat_map(|thread| state.live_sessions(*thread))
            .map(|(id, _)| id),
        );

        let commit = if running.is_empty() {
          build(state, &threads)
        } else {
          Commit::new()
        };

        let queued = threads
          .iter()
          .flat_map(|thread| Self::cancel_queue(state, *thread))
          .collect::<Vec<Event>>();

        Ok(Commit::new().events(queued).and(commit))
      })?;

      if running.is_empty() {
        return Ok(());
      }

      for session in running {
        self.end(session).await;
      }
    }
  }

  pub(super) async fn fork_thread(
    &self,
    command: CommandId,
    maker: Option<ThreadId>,
    thread: ThreadId,
    run: Option<RunId>,
  ) -> Result<ThreadId> {
    let source = self.log().thread(thread)?;

    let (run, checkpoint) = Self::forking(&self.log().read(), thread, run)?;

    let base = match &checkpoint {
      Some(checkpoint) => {
        Repository::open(&self.log().project(source.project)?.root)
          .await?
          .resolve(&format!("{checkpoint}^"))
          .await?
      }
      None => Repository::head(&source.worktree).await?,
    };

    let id = ThreadId::generate();

    self.log().decide(|state| {
      Self::forking(state, thread, Some(run))?;

      if let Some(maker) = maker {
        let open = state
          .threads()
          .values()
          .filter(|fork| {
            fork.maker == Some(maker) && fork.is_open() && !fork.archived
          })
          .count();

        ensure! {
          open < Self::MAX_FORKS,
          error::ForkLimit { max: Self::MAX_FORKS, thread: maker },
        }
      }

      let request = WorktreeRequest {
        base: Some(base),
        checkpoint,
        fetch: None,
      };

      Ok((
        id,
        Commit::new()
          .event(Event::ThreadCreated {
            id,
            parent: None,
            pending: true,
            project: source.project,
            title: format!("{} fork", source.title),
            worktree: self.0.worktrees.path(id),
          })
          .and(Self::requested(command, id, request))
          .event(Event::ThreadForked { id, maker, run })
          .receipt(command, &Response::ThreadCreated { thread: id }),
      ))
    })
  }

  fn forking(
    state: &State,
    thread: ThreadId,
    run: Option<RunId>,
  ) -> Result<(RunId, Option<String>)> {
    let id = match run {
      Some(run) => run,
      None => state
        .forkable(thread)
        .context(error::NothingToFork { id: thread })?,
    };

    let run = state.thread_run(thread, id)?;

    ensure!(!run.rewound, error::RunRewound { id });

    Ok((id, run.end.clone()))
  }

  pub(super) async fn idle(&self, thread: ThreadId) {
    self
      .log()
      .until(|state| state.running(thread).is_none())
      .await;
  }

  pub(crate) fn reopen_thread(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    self
      .log()
      .commit(|state| Self::reopening(state, command, id))
  }

  pub(super) fn reopened(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    let current = state.thread(thread)?;

    if !current.is_open() {
      return Self::reopening(state, command, thread);
    }

    match current.worktree_state {
      WorktreeState::Adding
      | WorktreeState::Ready
      | WorktreeState::Removed
      | WorktreeState::Setup => Ok(Commit::new()),
      WorktreeState::Cancelled | WorktreeState::Failed { .. } => Ok(
        Commit::new()
          .effect(Self::adding(state, command, thread)?)
          .event(Event::WorktreeRetried { thread }),
      ),
    }
  }

  fn reopening(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    Ok(
      Commit::new()
        .effect(Self::adding(state, command, thread)?)
        .event(Event::ThreadReopened { id: thread }),
    )
  }

  pub(super) fn requested(
    command: CommandId,
    thread: ThreadId,
    request: WorktreeRequest,
  ) -> Commit {
    let add = Effect::AddWorktree {
      request: request.clone(),
      thread,
    };

    Commit::new()
      .effect(add.enqueue(command))
      .event(Event::WorktreeRequested { request, thread })
  }

  async fn settle(&self, id: ThreadId, now: Timestamp) -> Result {
    let lease = self.log().decide(|state| {
      let lease = if state.settles(id, now) {
        self.0.worktrees.take(&state.thread(id)?.worktree)
      } else {
        None
      };

      Ok((lease, Commit::new()))
    })?;

    let Some(_lease) = lease else {
      return Ok(());
    };

    for session in self.running_sessions(id) {
      self.end(session).await;
    }

    self.log().commit(|state| {
      Ok(if state.settles(id, now) {
        Commit::new().event(Event::ThreadClosed { id })
      } else {
        Commit::new()
      })
    })
  }

  pub(super) async fn settle_inactive(&self, now: Timestamp) {
    let inactive = {
      let state = self.log().read();

      state
        .threads()
        .keys()
        .copied()
        .filter(|id| state.settles(*id, now))
        .collect::<Vec<ThreadId>>()
    };

    for id in inactive {
      self
        .settle(id, now)
        .await
        .report(format_args!("settle thread `{id}`"));
    }
  }

  pub(super) fn start_side_chat(
    &self,
    command: CommandId,
    source: ThreadId,
    text: String,
    attachments: Vec<Attachment>,
  ) -> Result<ThreadId> {
    let asked = !text.trim().is_empty() || !attachments.is_empty();

    let prompt = asked
      .then(|| Prompt::new(Origin::User, text, attachments))
      .transpose()?;

    self.log().decide(|state| {
      let current = state.thread(source)?;

      let harness = current
        .harness
        .clone()
        .context(error::ThreadNotStarted { id: source })?;

      self.0.harnesses.get(state.settings(), &harness)?;

      let thread = ThreadId::generate();

      let removed =
        current.is_open() && current.worktree_state == WorktreeState::Removed;

      let add = removed
        .then(|| Self::requested(command, thread, current.request.clone()));

      let title = prompt
        .as_ref()
        .map_or_else(|| Thread::SIDE_CHAT.into(), Prompt::title);

      let created = Self::reopened(state, command, source)?
        .event(Event::ThreadCreated {
          id: thread,
          parent: Some(source),
          pending: removed,
          project: current.project,
          title,
          worktree: current.worktree.clone(),
        })
        .and(add.unwrap_or_default())
        .event(Event::SideChatStarted { id: thread });

      let asked = prompt.map(|prompt| {
        let (run, queued) = prompt.queued(command, thread, harness.clone());

        let title = state.settings().titles(Some(current.project)).then(|| {
          Effect::Title {
            harness,
            run,
            thread,
          }
          .enqueue(command)
        });

        queued.effects(title)
      });

      Ok((
        thread,
        created
          .and(asked.unwrap_or_default())
          .receipt(command, &Response::ThreadCreated { thread }),
      ))
    })
  }

  pub(super) fn thread_created(
    &self,
    state: &State,
    command: CommandId,
    project: ProjectId,
    title: &str,
    base: Option<(String, String)>,
    checkout: Option<Utf8PathBuf>,
  ) -> (ThreadId, Commit) {
    let id = ThreadId::generate();

    let (name, base) = base.unzip();

    let fetch = (checkout.is_none()
      && state.settings().start_from_remote(Some(project)))
    .then(|| name.unwrap_or_else(|| Self::HEAD.into()));

    let request = WorktreeRequest {
      base,
      checkpoint: None,
      fetch,
    };

    (
      id,
      Commit::new()
        .event(Event::ThreadCreated {
          id,
          parent: None,
          pending: true,
          project,
          title: title.into(),
          worktree: checkout.unwrap_or_else(|| self.0.worktrees.path(id)),
        })
        .and(Self::requested(command, id, request)),
    )
  }
}

use super::*;

pub(crate) struct Remote {
  pub(crate) changes: Vec<Record>,
  pub(crate) client: Client,
  pub(crate) state: State,
  pub(crate) subscription: Subscription,
  pub(crate) tails: Vec<Tail>,
}

impl Remote {
  pub(crate) fn approval(&self, thread: ThreadId) -> Option<ApprovalId> {
    self.state.pending(thread).next().map(|(id, _)| id)
  }

  pub(crate) fn busy(&self, thread: ThreadId) -> bool {
    let held = self
      .state
      .threads()
      .get(&thread)
      .is_some_and(|thread| thread.queue() == QueueState::Paused);

    self.state.runs_of(thread).any(|(_, run)| match run.state {
      RunState::Cancelled
      | RunState::Completed { .. }
      | RunState::Failed { .. }
      | RunState::Limited { .. } => false,
      RunState::Queued => !held,
      RunState::Running => true,
    })
  }

  pub(crate) async fn connect(
    server: SocketAddr,
    data: &Utf8Path,
  ) -> Result<Self> {
    let token = mikage_client::token(data)?;

    let mut subscription = Subscription::new(server, &token, None);

    subscription.attach().await?;

    let mut state = State::default();

    let mut tails = Vec::new();

    let mut changes = Vec::new();

    let client = loop {
      match subscription.next().await {
        Feed::Connected(client) => break client,
        Feed::Disconnected | Feed::Mismatch(_) => {
          return error::ConnectionClosed.fail();
        }
        Feed::Notification(Notification::Event(record)) => {
          state.apply_at(&record.event, record.at)?;

          if matches!(record.event, Event::SettingChanged { .. }) {
            changes.push(record);
          }
        }
        Feed::Notification(Notification::Tail(tail)) => tails.push(tail),
        Feed::Notification(
          Notification::SetupTail(_) | Notification::Update(_),
        ) => {}
      }
    };

    Ok(Self {
      changes,
      client,
      state,
      subscription,
      tails,
    })
  }

  pub(crate) async fn next(&mut self) -> Result<Record> {
    loop {
      match self.subscription.next().await {
        Feed::Disconnected | Feed::Mismatch(_) => {
          return error::ConnectionClosed.fail();
        }
        Feed::Connected(_)
        | Feed::Notification(
          Notification::SetupTail(_)
          | Notification::Tail(_)
          | Notification::Update(_),
        ) => {}
        Feed::Notification(Notification::Event(record)) => {
          self.state.apply_at(&record.event, record.at)?;

          return Ok(record);
        }
      }
    }
  }

  pub(crate) fn owns(&self, thread: ThreadId, session: SessionId) -> bool {
    self
      .state
      .sessions()
      .get(&session)
      .is_some_and(|session| session.thread == thread)
  }

  pub(crate) fn project(&self, project: &str) -> Result<ProjectId> {
    let projects = self.state.projects();

    if let Ok(id) = project.parse::<ProjectId>()
      && projects.contains_key(&id)
    {
      return Ok(id);
    }

    let canonical = fs::canonicalize(project)
      .ok()
      .and_then(|path| Utf8PathBuf::try_from(path).ok());

    projects
      .iter()
      .find(|(_, found)| {
        found.root.as_str() == project
          || Some(&found.root) == canonical.as_ref()
      })
      .map(|(id, _)| *id)
      .context(error::ProjectUnknown { project })
  }

  pub(crate) fn running(&self, thread: ThreadId) -> Option<RunId> {
    self
      .state
      .runs_of(thread)
      .find(|(_, run)| run.state.is_active())
      .map(|(id, _)| id)
  }

  pub(crate) async fn wait_commit(&mut self, id: ThreadId) -> Result<&Thread> {
    let mut started = false;

    loop {
      let record = self.next().await?;

      started |= matches!(
        record.event,
        Event::WorktreeCommitting { thread, .. } if thread == id
      );

      if !started {
        continue;
      }

      match &self.state.thread(id)?.commit {
        Some(CommitState::Committing { .. }) => {}
        Some(CommitState::Failed { message }) => {
          return error::CommitFailed { message }.fail();
        }
        Some(CommitState::Committed { .. }) | None => {
          return Ok(self.state.thread(id)?);
        }
      }
    }
  }
}

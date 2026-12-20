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
    self
      .state
      .pending_approvals()
      .find(|(_, approval)| self.owns(thread, approval.session))
      .map(|(id, _)| *id)
  }

  pub(crate) fn automation(&self, id: AutomationId) -> Result<&Automation> {
    self
      .state
      .automations()
      .get(&id)
      .context(error::AutomationNotFound { id })
  }

  pub(crate) async fn connect(
    server: SocketAddr,
    data: &Utf8Path,
  ) -> Result<Self> {
    let token = Token::load_or_generate(data)?.to_string();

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
          state.apply(&record.event)?;

          if matches!(record.event, Event::SettingChanged { .. }) {
            changes.push(record);
          }
        }
        Feed::Notification(Notification::Tail(tail)) => tails.push(tail),
        Feed::Notification(Notification::Update(_)) => {}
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
      .runs()
      .iter()
      .find(|(_, run)| run.state.is_active() && run.thread == thread)
      .map(|(id, _)| *id)
  }

  pub(crate) fn sessions(&self, thread: ThreadId) -> Vec<SessionId> {
    self
      .state
      .sessions()
      .iter()
      .filter(|(_, session)| {
        session.thread == thread && session.state == SessionState::Running
      })
      .map(|(id, _)| *id)
      .collect()
  }

  pub(crate) fn thread(&self, id: ThreadId) -> Result<&Thread> {
    self
      .state
      .threads()
      .get(&id)
      .context(error::ThreadNotFound { id })
  }

  pub(crate) async fn wait_commit(&mut self, id: ThreadId) -> Result<&Thread> {
    let mut started = false;

    loop {
      match self.subscription.next().await {
        Feed::Disconnected | Feed::Mismatch(_) => {
          return error::ConnectionClosed.fail();
        }
        Feed::Connected(_)
        | Feed::Notification(Notification::Tail(_) | Notification::Update(_)) =>
          {}
        Feed::Notification(Notification::Event(record)) => {
          self.state.apply(&record.event)?;

          started |= matches!(
            record.event,
            Event::WorktreeCommitting { thread, .. } if thread == id
          );
        }
      }

      if !started {
        continue;
      }

      match &self.thread(id)?.commit {
        Some(CommitState::Committing { .. }) => {}
        Some(CommitState::Failed { message }) => {
          return error::CommitFailed { message }.fail();
        }
        Some(CommitState::Committed { .. }) | None => return self.thread(id),
      }
    }
  }
}

use super::*;

pub(crate) struct Remote {
  pub(crate) client: Client,
  pub(crate) notifications: mpsc::UnboundedReceiver<Notification>,
  pub(crate) state: State,
  pub(crate) tails: Vec<Tail>,
}

impl Remote {
  pub(crate) async fn connect(
    server: SocketAddr,
    data: &Utf8Path,
  ) -> Result<Self> {
    let token = Token::load_or_generate(data)?;

    let (client, mut notifications) =
      Client::connect(server, &token.to_string()).await?;

    client.subscribe(None).await?;

    let mut state = State::default();

    let mut tails = Vec::new();

    while let Ok(notification) = notifications.try_recv() {
      match notification {
        Notification::Event(record) => state.apply(&record.event)?,
        Notification::Tail(tail) => tails.push(tail),
        Notification::Update(_) => {}
      }
    }

    Ok(Self {
      client,
      notifications,
      state,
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

  pub(crate) fn running(&self, thread: ThreadId) -> Option<RunId> {
    self
      .state
      .runs()
      .iter()
      .find(|(_, run)| {
        matches!(run.state, RunState::Queued | RunState::Running)
          && run.thread == thread
      })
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
}

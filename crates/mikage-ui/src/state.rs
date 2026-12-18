use super::*;

pub(crate) struct State {
  pub(crate) composer: TextEdit,
  pub(crate) connection: Option<Connection>,
  pub(crate) error: Option<String>,
  pub(crate) harness: HarnessName,
  pub(crate) model: mikage_protocol::State,
  pub(crate) path: TextEdit,
  pub(crate) receiver: mpsc::Receiver<Message>,
  pub(crate) selection: Selection,
  pub(crate) sender: mpsc::Sender<Message>,
  pub(crate) streams: HashMap<SessionId, Transcript>,
  pub(crate) waker: Option<Waker>,
}

impl State {
  pub(crate) fn cancel(&self, run: RunId) {
    self.spawn(move |client, _| async move {
      client.cancel(run).await?;
      Ok(())
    });
  }

  pub(crate) fn new() -> Self {
    let (sender, receiver) = mpsc::channel();

    Self {
      composer: TextEdit::default(),
      connection: None,
      error: None,
      harness: HARNESS.parse().unwrap(),
      model: mikage_protocol::State::default(),
      path: TextEdit::default(),
      receiver,
      selection: Selection::None,
      sender,
      streams: HashMap::new(),
      waker: None,
    }
  }

  pub(crate) fn open_project(&mut self) {
    let path = self.path.text.trim();

    if path.is_empty() {
      return;
    }

    let home =
      dirs::home_dir().and_then(|home| Utf8PathBuf::try_from(home).ok());

    let root = expand_home(path, home.as_deref());

    self.path = TextEdit::default();

    self.spawn(move |client, sender| async move {
      let project = client.open_project(&root).await?;

      sender
        .send(Message::Select(Selection::Project(project)))
        .ok();

      Ok(())
    });
  }

  pub(crate) fn poll(&mut self, _: f64, _: &mut Tx) -> bool {
    let mut changed = false;

    while let Ok(message) = self.receiver.try_recv() {
      self.receive(message);
      changed = true;
    }

    changed
  }

  pub(crate) fn receive(&mut self, message: Message) {
    match message {
      Message::Connected(connection) => self.connection = Some(connection),
      Message::Disconnected => {
        self.connection = None;
        self.error = Some("disconnected from server".into());
      }
      Message::Error(error) => self.error = Some(error),
      Message::Notification(Notification::Event(record)) => {
        if let Event::RunStarted { session, .. } = &record.event {
          self.streams.remove(session);
        }

        if let Err(error) = self.model.apply(&record.event) {
          self.error = Some(error.to_string());
        }
      }
      Message::Notification(Notification::Update(update)) => {
        self
          .streams
          .entry(update.session)
          .or_default()
          .push(update.event);
      }
      Message::Select(selection) => self.selection = selection,
    }
  }

  pub(crate) fn resolve(
    &self,
    approval: ApprovalId,
    response: ApprovalResponse,
  ) {
    self.spawn(move |client, _| async move {
      client.resolve(approval, response).await?;
      Ok(())
    });
  }

  pub(crate) fn session(&self, thread: ThreadId) -> Option<SessionId> {
    self
      .model
      .sessions()
      .iter()
      .find(|(_, session)| {
        session.thread == thread && session.state == SessionState::Running
      })
      .map(|(id, _)| *id)
  }

  pub(crate) fn setup(&mut self, waker: Waker) {
    self.waker = Some(waker.clone());

    Backend {
      sender: self.sender.clone(),
      waker,
    }
    .start();
  }

  fn spawn<F, Fut>(&self, f: F)
  where
    F: FnOnce(Client, mpsc::Sender<Message>) -> Fut,
    Fut: Future<Output = Result<(), mikage_client::Error>> + Send + 'static,
  {
    let Some(connection) = &self.connection else {
      return;
    };

    let sender = self.sender.clone();

    let waker = self.waker.clone();

    let future = f(connection.client.clone(), sender.clone());

    connection.handle.spawn(async move {
      if let Err(error) = future.await {
        sender.send(Message::Error(error.to_string())).ok();
      }

      if let Some(waker) = waker {
        waker();
      }
    });
  }

  pub(crate) fn submit(&mut self) {
    let text = self.composer.text.trim().to_owned();

    if text.is_empty() {
      return;
    }

    self.composer = TextEdit::default();

    let harness = self.harness.clone();

    match self.selection {
      Selection::None => {}
      Selection::Project(project) => {
        self.spawn(move |client, sender| async move {
          let thread = client.create_thread(project, &text).await?;
          sender.send(Message::Select(Selection::Thread(thread))).ok();
          let session = client.start_session(thread, harness).await?;
          client.prompt(session, &text).await?;
          Ok(())
        });
      }
      Selection::Thread(thread) => {
        let session = self.session(thread);

        self.spawn(move |client, _| async move {
          let session = match session {
            Some(session) => session,
            None => client.start_session(thread, harness).await?,
          };
          client.prompt(session, &text).await?;
          Ok(())
        });
      }
    }
  }
}

fn expand_home(path: &str, home: Option<&Utf8Path>) -> Utf8PathBuf {
  let Some(home) = home else {
    return path.into();
  };

  if path == "~" {
    return home.into();
  }

  match path.strip_prefix("~/") {
    Some(rest) => home.join(rest),
    None => path.into(),
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{AgentEvent, Item, Record, Update},
  };

  #[test]
  fn expand_home() {
    #[track_caller]
    fn case(path: &str, expected: &str) {
      assert_eq!(
        super::expand_home(path, Some(Utf8Path::new("/foo"))),
        expected
      );
    }

    case("~", "/foo");
    case("~/bar", "/foo/bar");
    case("~bar", "~bar");
    case("/bar", "/bar");
  }

  #[test]
  fn receive() {
    let mut state = State::new();

    let session = SessionId::generate();

    let thread = ThreadId::generate();

    state.receive(Message::Notification(Notification::Update(Update {
      event: AgentEvent::MessageChunk { text: "foo".into() },
      session,
    })));

    assert_eq!(
      state.streams[&session].items(),
      [Item::Message { text: "foo".into() }],
    );

    state.receive(Message::Notification(Notification::Event(Record {
      event: Event::RunStarted {
        id: RunId::generate(),
        prompt: "foo".into(),
        session,
      },
      sequence: 1,
    })));

    assert_eq!(state.streams.get(&session), None);

    assert_eq!(
      state.error.as_deref(),
      Some(format!("session `{session}` not found").as_str()),
    );

    state.receive(Message::Select(Selection::Thread(thread)));

    assert_eq!(state.selection, Selection::Thread(thread));

    state.receive(Message::Disconnected);

    assert_eq!(state.error.as_deref(), Some("disconnected from server"));
  }
}

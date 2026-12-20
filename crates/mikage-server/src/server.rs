use super::*;

pub struct Server {
  build: Arc<str>,
  heartbeat: Duration,
  listener: TcpListener,
  orchestrator: Orchestrator,
  shutdown: Arc<Notify>,
  token: Arc<Token>,
}

impl Server {
  pub async fn bind(
    orchestrator: Orchestrator,
    address: SocketAddr,
    token: Token,
    build: &str,
    heartbeat: Duration,
  ) -> Result<Self> {
    let listener = TcpListener::bind(address)
      .await
      .context(error::Bind { address })?;

    Ok(Self {
      build: build.into(),
      heartbeat,
      listener,
      orchestrator,
      shutdown: Arc::new(Notify::new()),
      token: Arc::new(token),
    })
  }

  pub fn local_addr(&self) -> Result<SocketAddr> {
    self.listener.local_addr().context(error::LocalAddress)
  }

  pub async fn run(self) -> Result {
    loop {
      let (stream, address) = tokio::select! {
        accepted = self.listener.accept() => accepted.context(error::Accept)?,
        () = self.shutdown.notified() => return Ok(()),
      };

      let peer = Peer {
        build: self.build.clone(),
        heartbeat: self.heartbeat,
        orchestrator: self.orchestrator.clone(),
        shutdown: self.shutdown.clone(),
        token: self.token.clone(),
      };

      tokio::spawn(async move {
        if let Err(error) = peer.serve(stream).await {
          eprintln!("error: connection from {address}: {error}");
        }
      });
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{Event, HEARTBEAT, Record, WorktreeState},
    tokio_tungstenite::{
      MaybeTlsStream, tungstenite::client::IntoClientRequest,
    },
  };

  struct Client(WebSocketStream<MaybeTlsStream<TcpStream>>);

  impl Client {
    async fn recv(&mut self) -> ServerMessage {
      let Message::Text(text) = self.0.next().await.unwrap().unwrap() else {
        panic!("expected text message");
      };

      match serde_json::from_str(&text).unwrap() {
        ServerMessage::Event(record) => {
          assert!(record.at.is_some());
          ServerMessage::Event(Record { at: None, ..record })
        }
        message => message,
      }
    }

    async fn send(&mut self, message: &ClientMessage) {
      self
        .0
        .send(Message::text(serde_json::to_string(message).unwrap()))
        .await
        .unwrap();
    }
  }

  async fn connect(address: SocketAddr, token: &Token) -> Client {
    let mut request = format!("ws://{address}").into_client_request().unwrap();

    request.headers_mut().insert(
      header::AUTHORIZATION,
      format!("Bearer {token}").parse().unwrap(),
    );

    Client(tokio_tungstenite::connect_async(request).await.unwrap().0)
  }

  async fn server(fixture: &Fixture) -> (SocketAddr, Token) {
    let token = Token::load_or_generate(&fixture.data).unwrap();

    let server = Server::bind(
      fixture.orchestrator.clone(),
      "127.0.0.1:0".parse().unwrap(),
      Token::load_or_generate(&fixture.data).unwrap(),
      "foo",
      HEARTBEAT,
    )
    .await
    .unwrap();

    let address = server.local_addr().unwrap();

    tokio::spawn(server.run());

    (address, token)
  }

  #[tokio::test]
  async fn shutdown() {
    let fixture = Fixture::default();

    let token = Token::load_or_generate(&fixture.data).unwrap();

    let server = Server::bind(
      fixture.orchestrator.clone(),
      "127.0.0.1:0".parse().unwrap(),
      Token::load_or_generate(&fixture.data).unwrap(),
      "foo",
      HEARTBEAT,
    )
    .await
    .unwrap();

    let address = server.local_addr().unwrap();

    let running = tokio::spawn(server.run());

    let mut request = format!("ws://{address}").into_client_request().unwrap();

    request.headers_mut().insert(
      header::AUTHORIZATION,
      format!("Bearer {token}").parse().unwrap(),
    );

    let (websocket, response) =
      tokio_tungstenite::connect_async(request).await.unwrap();

    assert_eq!(response.headers()[BUILD], "foo");

    assert_eq!(
      response.headers()[PID],
      std::process::id().to_string().as_str(),
    );

    Client(websocket)
      .send(&ClientMessage::Shutdown { id: 0 })
      .await;

    running.await.unwrap().unwrap();
  }

  #[tokio::test(start_paused = true)]
  async fn heartbeat() {
    let fixture = Fixture::default();

    let (address, token) = server(&fixture).await;

    let mut client = connect(address, &token).await;

    for _ in 0..2 {
      assert_eq!(
        client.0.next().await.unwrap().unwrap(),
        Message::Ping(Bytes::new()),
      );
    }
  }

  #[tokio::test]
  async fn ordered() {
    let fixture = Fixture::default();

    let (address, token) = server(&fixture).await;

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    let mut client = connect(address, &token).await;

    client
      .send(&ClientMessage::Subscribe { after: None, id: 0 })
      .await;

    while client.recv().await
      != (ServerMessage::Response {
        id: 0,
        response: Response::Done,
      })
    {}

    let run = orchestrator.prompt(session, "flood 100").unwrap();

    let mut updates = 0;

    loop {
      match client.recv().await {
        ServerMessage::Event(Record {
          event: Event::RunCompleted { id, .. },
          ..
        }) if id == run => break,
        ServerMessage::Update { .. } => updates += 1,
        _ => {}
      }
    }

    assert_eq!(updates, 100);
  }

  #[tokio::test]
  async fn rpc() {
    let fixture = Fixture::default();

    let (address, token) = server(&fixture).await;

    let mut client = connect(address, &token).await;

    client
      .send(&ClientMessage::Command {
        command: Command::OpenProject {
          root: fixture.repository.clone(),
        },
        id: 0,
        request: None,
      })
      .await;

    let ServerMessage::Response {
      id: 0,
      response: Response::ProjectOpened { project },
    } = client.recv().await
    else {
      panic!("expected project opened response");
    };

    client
      .send(&ClientMessage::Command {
        command: Command::CreateThread {
          base: None,
          project,
          title: "foo".into(),
        },
        id: 1,
        request: None,
      })
      .await;

    let ServerMessage::Response {
      id: 1,
      response: Response::ThreadCreated { thread },
    } = client.recv().await
    else {
      panic!("expected thread created response");
    };

    fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await;

    client
      .send(&ClientMessage::Subscribe {
        after: Some(1),
        id: 2,
      })
      .await;

    let (base, worktree) = {
      let state = fixture.orchestrator.state();
      let state = state.borrow();
      let thread = &state.threads()[&thread];
      (thread.base.clone(), thread.worktree.clone())
    };

    assert_eq!(
      client.recv().await,
      ServerMessage::Event(Record {
        at: None,
        event: Event::ThreadCreated {
          id: thread,
          parent: None,
          pending: true,
          project,
          title: "foo".into(),
          worktree,
        },
        sequence: 2,
      }),
    );

    assert_eq!(
      client.recv().await,
      ServerMessage::Event(Record {
        at: None,
        event: Event::WorktreeAdded {
          base,
          branch: Some(format!("mikage/{thread}")),
          remote: None,
          thread,
        },
        sequence: 3,
      }),
    );

    assert_eq!(
      client.recv().await,
      ServerMessage::Response {
        id: 2,
        response: Response::Done,
      },
    );

    client
      .send(&ClientMessage::Command {
        command: Command::CloseThread { thread },
        id: 3,
        request: None,
      })
      .await;

    let mut messages = vec![client.recv().await, client.recv().await];

    messages.sort_by_key(|message| serde_json::to_string(message).unwrap());

    assert_eq!(
      messages,
      [
        ServerMessage::Event(Record {
          at: None,
          event: Event::ThreadClosed { id: thread },
          sequence: 4,
        }),
        ServerMessage::Response {
          id: 3,
          response: Response::Done,
        },
      ],
    );
  }

  #[tokio::test]
  async fn unauthorized() {
    let fixture = Fixture::default();

    let (address, _) = server(&fixture).await;

    let tungstenite::Error::Http(response) =
      tokio_tungstenite::connect_async(format!("ws://{address}"))
        .await
        .unwrap_err()
    else {
      panic!("expected http error");
    };

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
  }
}

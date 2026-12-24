use super::*;

pub struct Server {
  listener: TcpListener,
  peer: Peer,
}

impl Server {
  const ACCEPT_DELAY: Duration = Duration::from_millis(100);

  const GRACE: Duration = Duration::from_secs(1);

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
      listener,
      peer: Peer {
        build: build.into(),
        heartbeat,
        orchestrator,
        stopping: watch::Sender::default(),
        token: Arc::new(token),
      },
    })
  }

  pub fn local_addr(&self) -> Result<SocketAddr> {
    self.listener.local_addr().context(error::LocalAddress)
  }

  pub async fn run(self) -> Result {
    let mut connections = JoinSet::new();

    let result = loop {
      let accepted = tokio::select! {
        accepted = self.listener.accept() => accepted,
        failure = self.peer.orchestrator.failed() => {
          break match failure {
            Failure::Database => error::DatabaseFailed.fail(),
            Failure::Internal => error::Internal.fail(),
          };
        }
        Some(_) = connections.join_next() => continue,
        () = self.peer.stopped() => break Ok(()),
      };

      let (stream, address) = match accepted {
        Ok(accepted) => accepted,
        Err(error) => {
          eprintln!("error: failed to accept connection: {error}");
          tokio::time::sleep(Self::ACCEPT_DELAY).await;
          continue;
        }
      };

      let peer = self.peer.clone();

      connections.spawn(async move {
        if let Err(error) = peer.serve(stream).await {
          eprintln!("error: connection from {address}: {}", ErrorChain(&error));
        }
      });
    };

    drop(self.listener);

    self.peer.stopping.send_replace(true);

    tokio::time::timeout(Self::GRACE, connections.join_all())
      .await
      .ok();

    result
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{
      Command, Event, HEARTBEAT, Hello, Placement, Record, ThreadState,
      WorktreeRequest, WorktreeStage, WorktreeState,
    },
    std::assert_matches,
    tokio::{io::AsyncReadExt, net::TcpStream, runtime::Runtime},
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

    let mut client =
      Client(tokio_tungstenite::connect_async(request).await.unwrap().0);

    assert_eq!(
      client.recv().await,
      ServerMessage::Hello(Hello {
        build: "foo".into(),
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").into(),
      }),
    );

    client
  }

  async fn server(
    fixture: &Fixture,
  ) -> (SocketAddr, Token, JoinHandle<Result>) {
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

    (address, token, tokio::spawn(server.run()))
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

    let running = tokio::task::spawn_blocking(move || {
      Runtime::new().unwrap().block_on(server.run())
    });

    let mut client = connect(address, &token).await;

    client
      .send(&ClientMessage::Command {
        command: Command::OpenProject {
          root: fixture.repository.clone(),
        },
        id: 0,
      })
      .await;

    client.send(&ClientMessage::Shutdown { id: 1 }).await;

    let mut replies = Vec::new();

    for _ in 0..2 {
      replies.push(client.recv().await);
    }

    replies.sort_by_key(|reply| match reply {
      ServerMessage::Response { id, .. } => *id,
      _ => u64::MAX,
    });

    let project = *fixture
      .orchestrator
      .state()
      .borrow()
      .projects()
      .keys()
      .next()
      .unwrap();

    assert_eq!(
      replies,
      [
        ServerMessage::Response {
          id: 0,
          response: Response::ProjectOpened { project },
        },
        ServerMessage::Response {
          id: 1,
          response: Response::Done,
        },
      ],
    );

    assert_matches!(client.0.next().await, Some(Ok(Message::Close(_))));

    running.await.unwrap().unwrap();
  }

  #[tokio::test]
  async fn disconnect() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.thread().await;

    orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    let (address, token, _) = server(&fixture).await;

    let mut client = connect(address, &token).await;

    client
      .send(&ClientMessage::Command {
        command: Command::CloseThread { thread },
        id: 0,
      })
      .await;

    drop(client);

    fixture
      .wait(|state| state.threads()[&thread].state == ThreadState::Closed)
      .await;
  }

  #[tokio::test(start_paused = true)]
  async fn heartbeat() {
    let fixture = Fixture::default();

    let (address, token, _) = server(&fixture).await;

    let mut idle = TcpStream::connect(address).await.unwrap();

    let mut client = connect(address, &token).await;

    for _ in 0..2 {
      assert_eq!(
        client.0.next().await.unwrap().unwrap(),
        Message::Ping(Bytes::new()),
      );
    }

    assert_eq!(idle.read(&mut [0]).await.unwrap(), 0);
  }

  #[tokio::test]
  async fn lag() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.thread().await;

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    let token = Token::load_or_generate(&fixture.data).unwrap();

    let mut request = "ws://foo".into_client_request().unwrap();

    request.headers_mut().insert(
      header::AUTHORIZATION,
      format!("Bearer {token}").parse().unwrap(),
    );

    let (client, stream) = tokio::io::duplex(64);

    let serving = tokio::spawn(
      Peer {
        build: "foo".into(),
        heartbeat: HEARTBEAT,
        orchestrator: orchestrator.clone(),
        stopping: watch::Sender::default(),
        token: Arc::new(token),
      }
      .serve(stream),
    );

    let mut client = tokio_tungstenite::client_async(request, client)
      .await
      .unwrap()
      .0;

    client
      .send(Message::text(
        serde_json::to_string(&ClientMessage::Subscribe { after: None, id: 0 })
          .unwrap(),
      ))
      .await
      .unwrap();

    fixture.prompt(session, "flood 2000");

    assert_eq!(
      serving.await.unwrap().unwrap_err().to_string(),
      "client fell behind",
    );
  }

  #[tokio::test]
  async fn ordered() {
    let fixture = Fixture::default();

    let (address, token, _) = server(&fixture).await;

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.thread().await;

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

    let run = fixture.prompt(session, "flood 100");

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

    let (address, token, _) = server(&fixture).await;

    let mut client = connect(address, &token).await;

    client
      .0
      .send(Message::text(r#"{"id":0,"type":"foo"}"#))
      .await
      .unwrap();

    assert_eq!(
      client.recv().await,
      ServerMessage::Error {
        id: 0,
        message: "failed to deserialize client message: unknown variant \
                  `foo`, expected one of `command`, `shutdown`, \
                  `subscribe` at line 1 column 20"
          .into(),
      },
    );

    client
      .send(&ClientMessage::Command {
        command: Command::OpenProject {
          root: fixture.repository.clone(),
        },
        id: 0,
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
          placement: Placement::Worktree { base: None },
          project,
          title: "foo".into(),
        },
        id: 1,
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
        event: Event::WorktreeRequested {
          request: WorktreeRequest {
            fetch: Some("HEAD".into()),
            ..WorktreeRequest::default()
          },
          thread,
        },
        sequence: 3,
      }),
    );

    assert_eq!(
      client.recv().await,
      ServerMessage::Event(Record {
        at: None,
        event: Event::WorktreeBranched {
          branch: Some("mikage/foo".into()),
          remote: None,
          thread,
        },
        sequence: 4,
      }),
    );

    assert_eq!(
      client.recv().await,
      ServerMessage::Event(Record {
        at: None,
        event: Event::WorktreeProgressed {
          stage: WorktreeStage::CheckingOut,
          thread,
        },
        sequence: 5,
      }),
    );

    assert_eq!(
      client.recv().await,
      ServerMessage::Event(Record {
        at: None,
        event: Event::WorktreeAdded {
          base,
          branch: Some("mikage/foo".into()),
          remote: None,
          thread,
        },
        sequence: 6,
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
          sequence: 7,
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

    let (address, ..) = server(&fixture).await;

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

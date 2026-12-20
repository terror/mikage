use super::*;

pub struct Subscription {
  address: SocketAddr,
  after: Option<u64>,
  build: Option<String>,
  delay: Duration,
  notifications: Option<mpsc::UnboundedReceiver<Notification>>,
  online: bool,
  pending: Option<Client>,
  token: String,
}

impl Subscription {
  const DELAY: Duration = Duration::from_secs(1);

  const MAX_DELAY: Duration = Duration::from_secs(30);

  async fn attach(&mut self) -> Result {
    let (client, notifications) =
      Client::connect(self.address, &self.token).await?;

    ensure! {
      self.build.is_none() || client.build() == self.build.as_deref(),
      error::BuildChanged {
        build: client.build().map(str::to_owned),
      },
    }

    client.subscribe(self.after).await?;

    self.notifications = Some(notifications);
    self.pending = Some(client);

    Ok(())
  }

  fn backoff(delay: Duration) -> Duration {
    (delay * 2).min(Self::MAX_DELAY)
  }

  pub async fn new(
    address: SocketAddr,
    token: &str,
    client: Client,
    notifications: mpsc::UnboundedReceiver<Notification>,
  ) -> Result<Self> {
    client.subscribe(None).await?;

    Ok(Self {
      address,
      after: None,
      build: client.build().map(str::to_owned),
      delay: Self::DELAY,
      notifications: Some(notifications),
      online: true,
      pending: Some(client),
      token: token.into(),
    })
  }

  pub async fn next(&mut self) -> Feed {
    loop {
      let Some(notifications) = &mut self.notifications else {
        if self.attach().await.is_ok() {
          continue;
        }

        if self.online {
          self.online = false;
          return Feed::Disconnected;
        }

        tokio::time::sleep(self.delay).await;

        self.delay = Self::backoff(self.delay);

        continue;
      };

      let notification = match self.pending.take() {
        Some(client) => match notifications.try_recv() {
          Ok(notification) => {
            self.pending = Some(client);
            Some(notification)
          }
          Err(TryRecvError::Disconnected) => None,
          Err(TryRecvError::Empty) => {
            self.delay = Self::DELAY;
            self.online = true;
            return Feed::Connected(client);
          }
        },
        None => notifications.recv().await,
      };

      let Some(notification) = notification else {
        self.reset();
        continue;
      };

      if let Notification::Event(record) = &notification {
        match record
          .sequence
          .cmp(&self.after.map_or(1, |after| after + 1))
        {
          cmp::Ordering::Equal => self.after = Some(record.sequence),
          cmp::Ordering::Greater => {
            self.reset();
            continue;
          }
          cmp::Ordering::Less => continue,
        }
      }

      return Feed::Notification(notification);
    }
  }

  fn reset(&mut self) {
    self.notifications = None;
    self.pending = None;
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{Event, HEARTBEAT, Record, ThreadId, WorktreeState},
    mikage_server::{Server, Token},
    tokio::net::TcpListener,
  };

  async fn connection(
    subscription: &mut Subscription,
    clients: &mut Vec<Client>,
  ) -> Vec<Option<u64>> {
    let mut feeds = Vec::new();

    loop {
      match subscription.next().await {
        Feed::Connected(client) => {
          clients.push(client);
          feeds.push(None);
          return feeds;
        }
        Feed::Disconnected => panic!("unexpected disconnect"),
        Feed::Notification(Notification::Event(record)) => {
          feeds.push(Some(record.sequence));
        }
        Feed::Notification(Notification::Tail(_) | Notification::Update(_)) => {
        }
      }
    }
  }

  #[test]
  fn backoff() {
    #[track_caller]
    fn case(delay: u64, expected: u64) {
      assert_eq!(
        Subscription::backoff(Duration::from_secs(delay)),
        Duration::from_secs(expected),
      );
    }

    case(1, 2);
    case(16, 30);
    case(30, 30);
  }

  #[tokio::test]
  async fn gap() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
      for (after, sequences) in [(None, [1, 3]), (Some(1), [1, 2])] {
        let (stream, _) = listener.accept().await.unwrap();

        let mut websocket =
          tokio_tungstenite::accept_async(stream).await.unwrap();

        let Some(Ok(Message::Text(text))) = websocket.next().await else {
          panic!("expected text message");
        };

        assert_eq!(
          serde_json::from_str::<ClientMessage>(&text).unwrap(),
          ClientMessage::Subscribe { after, id: 0 },
        );

        let replies = sequences
          .map(|sequence| {
            ServerMessage::Event(Record {
              at: None,
              event: Event::ThreadClosed {
                id: ThreadId::generate(),
              },
              sequence,
            })
          })
          .into_iter()
          .chain([ServerMessage::Response {
            id: 0,
            response: Response::Done,
          }]);

        for reply in replies {
          websocket
            .send(Message::text(serde_json::to_string(&reply).unwrap()))
            .await
            .unwrap();
        }

        while let Some(Ok(_)) = websocket.next().await {}
      }
    });

    let (client, notifications) =
      Client::connect(address, "foo").await.unwrap();

    let mut subscription =
      Subscription::new(address, "foo", client, notifications)
        .await
        .unwrap();

    let mut clients = Vec::new();

    assert_eq!(
      connection(&mut subscription, &mut clients).await,
      [Some(1), Some(2), None],
    );

    drop((clients, subscription));

    server.await.unwrap();
  }

  #[tokio::test]
  async fn lag() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let token = Token::load_or_generate(&fixture.data).unwrap();

    let server = Server::bind(
      orchestrator.clone(),
      "127.0.0.1:0".parse().unwrap(),
      Token::load_or_generate(&fixture.data).unwrap(),
      "foo",
      HEARTBEAT,
    )
    .await
    .unwrap();

    let address = server.local_addr().unwrap();

    tokio::spawn(server.run());

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    orchestrator
      .state()
      .wait_for(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await
      .unwrap();

    let token = token.to_string();

    let (client, notifications) =
      Client::connect(address, &token).await.unwrap();

    let mut subscription =
      Subscription::new(address, &token, client, notifications)
        .await
        .unwrap();

    let mut clients = Vec::new();

    let mut feeds = connection(&mut subscription, &mut clients).await;

    let before = orchestrator
      .subscribe(0)
      .unwrap()
      .records
      .last()
      .unwrap()
      .sequence;

    for _ in 0..1100 {
      orchestrator
        .send(
          CommandId::generate(),
          thread,
          "bar".parse().unwrap(),
          "foo".into(),
          Vec::new(),
          false,
        )
        .await
        .unwrap();
    }

    let head = orchestrator
      .subscribe(0)
      .unwrap()
      .records
      .last()
      .unwrap()
      .sequence;

    feeds.extend(connection(&mut subscription, &mut clients).await);

    feeds.retain(|feed| feed.is_none_or(|sequence| sequence <= head));

    assert_eq!(
      feeds,
      (1..=before)
        .map(Some)
        .chain([None])
        .chain((before + 1..=head).map(Some))
        .chain([None])
        .collect::<Vec<Option<u64>>>(),
    );
  }
}

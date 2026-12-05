use super::*;

pub struct Daemon {
  pub(crate) changes: watch::Sender<()>,
  pub(crate) commands: mpsc::Sender<Command>,
  connections: AtomicU64,
  instance: u64,
  pub(crate) reap: Notify,
  pub(crate) snapshots: mpsc::UnboundedSender<PaneId>,
  pub(crate) state: Mutex<State>,
}

impl Daemon {
  const COMMANDS: usize = 1 << 6;

  async fn drive(
    self: Arc<Self>,
    client: Client,
    updates: mpsc::UnboundedReceiver<Result<Update, mikage_tmux::Error>>,
    commands: mpsc::Receiver<Command>,
    snapshots: mpsc::UnboundedReceiver<PaneId>,
  ) -> Result {
    let commander = Commander {
      claims: Claims::default(),
      client: &client,
      daemon: &self,
    };

    let result = tokio::select! {
      result = self.pump(updates) => result,
      result = commander.run(commands, snapshots) => result,
    };

    self.state.lock().await.closed = true;

    self.changes.send_replace(());

    result
  }

  pub fn new(
    client: Client,
    updates: mpsc::UnboundedReceiver<Result<Update, mikage_tmux::Error>>,
  ) -> (Arc<Self>, impl Future<Output = Result>) {
    Self::with_capacity(client, updates, Ring::CAPACITY)
  }

  async fn pump(
    &self,
    mut updates: mpsc::UnboundedReceiver<Result<Update, mikage_tmux::Error>>,
  ) -> Result {
    while let Some(update) = updates.recv().await {
      let mut state = self.state.lock().await;

      match update? {
        Update::Notification(
          Notification::ExtendedOutput { data, pane, .. }
          | Notification::Output { data, pane },
        ) => state.pane(pane).output(&data),
        Update::Notification(Notification::LayoutChange { layout, .. }) => {
          for (pane, size) in layout.parse::<Layout>()?.0 {
            state.pane(pane).resize(size);
          }

          self.reap.notify_one();
        }
        Update::Notification(
          Notification::UnlinkedWindowClose { .. }
          | Notification::WindowClose { .. },
        ) => {
          self.reap.notify_one();
          continue;
        }
        Update::Notification(_) => continue,
        Update::Panes(panes) => {
          state.panes.retain(|pane, _| panes.contains(pane));
        }
        Update::Snapshot(snapshot) => {
          state
            .pane(snapshot.pane)
            .snapshot(snapshot.size, snapshot.data);
        }
      }

      self.changes.send_replace(());
    }

    Ok(())
  }

  pub async fn serve<S: AsyncRead + AsyncWrite + Unpin>(
    &self,
    stream: S,
  ) -> Result {
    let (reader, writer) = split(stream);

    let mut reader = FrameReader::new(reader);
    let mut writer = FrameWriter::new(writer);

    Hello::accept(&mut reader, &mut writer, self.instance).await?;

    let connection = Connection {
      cursors: Mutex::default(),
      daemon: self,
      id: ConnectionId(self.connections.fetch_add(1, Ordering::Relaxed)),
      wake: Notify::new(),
    };

    let result = tokio::select! {
      result = connection.read(reader) => result,
      result = connection.write(writer) => result,
    };

    connection.close().await;

    result
  }

  pub(crate) fn with_capacity(
    client: Client,
    updates: mpsc::UnboundedReceiver<Result<Update, mikage_tmux::Error>>,
    capacity: usize,
  ) -> (Arc<Self>, impl Future<Output = Result>) {
    let (commands, receiver) = mpsc::channel(Self::COMMANDS);

    let (snapshots, requests) = mpsc::unbounded_channel();

    let daemon = Arc::new(Self {
      changes: watch::Sender::new(()),
      commands,
      connections: AtomicU64::new(0),
      instance: RandomState::new().hash_one(()),
      reap: Notify::new(),
      snapshots,
      state: Mutex::new(State {
        capacity,
        closed: false,
        panes: HashMap::new(),
      }),
    });

    (
      daemon.clone(),
      daemon.drive(client, updates, receiver, requests),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const INITIAL: Size = Size {
    columns: 40,
    rows: 10,
  };

  const LARGE: Size = Size {
    columns: 80,
    rows: 24,
  };

  const PANE: PaneId = PaneId(0);

  const SMALL: Size = Size {
    columns: 20,
    rows: 5,
  };

  const WINDOW: WindowId = WindowId(0);

  struct Raw {
    reader: FrameReader<ReadHalf<DuplexStream>>,
    writer: FrameWriter<WriteHalf<DuplexStream>>,
  }

  struct Test {
    daemon: Arc<Daemon>,
    server: TestServer,
  }

  trait ViewerExt {
    async fn message(&mut self) -> Option<ServerMessage>;

    async fn output(&mut self, offset: u64, expected: &[u8]);

    async fn snapshot(&mut self, offset: u64, size: Size, expected: &str);
  }

  impl Raw {
    async fn receive(&mut self) -> Option<ServerMessage> {
      within(self.reader.receive()).await.unwrap()
    }

    async fn send(&mut self, message: ClientMessage) {
      self.writer.send(&message).await.unwrap();
    }
  }

  impl Test {
    async fn buffered(&self, end: u64) {
      within(async {
        let mut changes = self.daemon.changes.subscribe();

        while self.daemon.state.lock().await.pane(PANE).end() != end {
          changes.changed().await.unwrap();
        }
      })
      .await;
    }

    async fn new(capacity: usize) -> Self {
      Self::serve(TestServer::echo(), capacity).await
    }

    async fn raw(&self) -> Raw {
      let (reader, writer) = split(self.stream());

      let mut raw = Raw {
        reader: FrameReader::new(reader),
        writer: FrameWriter::new(writer),
      };

      assert_eq!(
        within(Hello::connect(&mut raw.reader, &mut raw.writer))
          .await
          .unwrap(),
        self.daemon.instance,
      );

      raw
    }

    async fn serve(server: TestServer, capacity: usize) -> Self {
      let (client, updates) =
        within(Client::attach(Some(&server.socket()), "foo"))
          .await
          .unwrap();

      let (daemon, driver) = Daemon::with_capacity(client, updates, capacity);

      tokio::spawn(driver);

      Self { daemon, server }
    }

    fn stream(&self) -> DuplexStream {
      let (client, server) = duplex(1 << 16);

      let daemon = self.daemon.clone();

      tokio::spawn(async move { daemon.serve(server).await });

      client
    }

    async fn viewer(&self) -> Viewer<DuplexStream> {
      within(Viewer::connect(self.stream())).await.unwrap()
    }
  }

  impl ViewerExt for Viewer<DuplexStream> {
    async fn message(&mut self) -> Option<ServerMessage> {
      within(self.next()).await.unwrap()
    }

    async fn output(&mut self, offset: u64, expected: &[u8]) {
      let mut received = Vec::new();

      while received.len() < expected.len() {
        let Some(ServerMessage::Output {
          data,
          offset: start,
          pane: PANE,
        }) = self.message().await
        else {
          panic!("expected output");
        };

        assert_eq!(start, offset + received.len() as u64);

        received.extend(data);
      }

      assert_eq!(received, expected);
    }

    async fn snapshot(&mut self, offset: u64, size: Size, expected: &str) {
      let Some(ServerMessage::Snapshot {
        data,
        offset: start,
        pane: PANE,
        size: actual,
      }) = self.message().await
      else {
        panic!("expected snapshot");
      };

      assert_eq!((start, actual), (offset, size));

      let mut terminal = vt100::Parser::new(
        NonZeroU16::new(size.rows).unwrap(),
        NonZeroU16::new(size.columns).unwrap(),
        0,
      );

      terminal.process(&data);

      assert_eq!(terminal.screen().contents().trim_end(), expected);
    }
  }

  #[tokio::test]
  async fn claims_on_missing_windows_are_ignored() {
    let test = Test::new(16).await;

    let mut viewer = test.viewer().await;

    viewer.watch(PANE).await.unwrap();

    viewer.snapshot(1, INITIAL, "foo").await;

    viewer.claim(WindowId(1), SMALL).await.unwrap();

    viewer.snapshot(3, LARGE, "foo").await;

    viewer.input(PANE, b"bar").await.unwrap();

    viewer.output(3, b"bar").await;
  }

  #[tokio::test]
  async fn claims_resize_the_window() {
    let test = Test::new(16).await;

    let mut viewer = test.viewer().await;

    viewer.watch(PANE).await.unwrap();

    viewer.snapshot(1, INITIAL, "foo").await;

    viewer.claim(WINDOW, SMALL).await.unwrap();

    viewer.snapshot(3, SMALL, "foo").await;

    viewer.release(WINDOW).await.unwrap();

    viewer.snapshot(5, LARGE, "foo").await;
  }

  #[tokio::test]
  async fn disconnecting_releases_claims() {
    let test = Test::new(16).await;

    let mut foo = test.viewer().await;
    let mut bar = test.viewer().await;

    bar.watch(PANE).await.unwrap();

    bar.snapshot(1, INITIAL, "foo").await;

    foo.claim(WINDOW, SMALL).await.unwrap();

    bar.snapshot(3, SMALL, "foo").await;

    drop(foo);

    bar.snapshot(5, LARGE, "foo").await;
  }

  #[tokio::test]
  async fn input_reaches_the_pane() {
    let test = Test::new(1 << 16).await;

    let mut viewer = test.viewer().await;

    viewer.watch(PANE).await.unwrap();

    viewer.snapshot(1, INITIAL, "foo").await;

    let data = (0..=u8::MAX).cycle().take(3000).collect::<Vec<u8>>();

    viewer.input(PANE, &data).await.unwrap();
    viewer.input(PANE, b"").await.unwrap();
    viewer.input(PANE, b"bar").await.unwrap();

    viewer.output(1, &[data.as_slice(), b"bar"].concat()).await;
  }

  #[tokio::test]
  async fn input_to_missing_panes_is_ignored() {
    let test = Test::new(16).await;

    let mut viewer = test.viewer().await;

    viewer.watch(PANE).await.unwrap();

    viewer.snapshot(1, INITIAL, "foo").await;

    viewer.input(PaneId(1), b"bar").await.unwrap();
    viewer.input(PANE, b"baz").await.unwrap();

    viewer.output(1, b"baz").await;
  }

  #[tokio::test]
  async fn killed_panes_are_closed() {
    for (create, kill) in [
      (
        ["split-window", "-t", "%0", "cat"].as_slice(),
        ["kill-pane", "-t", "%1"].as_slice(),
      ),
      (&["new-window", "-d", "cat"], &["kill-window", "-t", "@1"]),
      (
        &["new-session", "-d", "-s", "bar", "cat"],
        &["kill-session", "-t", "bar"],
      ),
    ] {
      let test = Test::new(16).await;

      test.server.tmux(create);

      let mut viewer = test.viewer().await;

      viewer.watch(PaneId(1)).await.unwrap();

      let Some(ServerMessage::Snapshot {
        pane: PaneId(1), ..
      }) = viewer.message().await
      else {
        panic!("expected snapshot");
      };

      test.server.tmux(kill);

      assert_eq!(
        viewer.message().await,
        Some(ServerMessage::Closed { pane: PaneId(1) }),
      );

      assert!(
        !test
          .daemon
          .state
          .lock()
          .await
          .panes
          .contains_key(&PaneId(1)),
      );
    }
  }

  #[tokio::test]
  async fn lagging_viewers_are_sent_a_snapshot() {
    let test = Test::new(4).await;

    let mut viewer = test.viewer().await;

    viewer.watch(PANE).await.unwrap();

    viewer.snapshot(1, INITIAL, "foo").await;

    test.server.keys(b"barbaz");

    test.buffered(7).await;

    within(viewer.reconnect(test.stream())).await.unwrap();

    viewer.snapshot(8, INITIAL, "foobarbaz").await;
  }

  #[tokio::test]
  async fn missing_panes_are_closed() {
    let test = Test::new(16).await;

    let mut raw = test.raw().await;

    for have in [None, Some(0)] {
      raw
        .send(ClientMessage::Watch {
          have,
          pane: PaneId(1),
        })
        .await;

      assert_eq!(
        raw.receive().await,
        Some(ServerMessage::Closed { pane: PaneId(1) }),
      );

      assert!(
        !test
          .daemon
          .state
          .lock()
          .await
          .panes
          .contains_key(&PaneId(1)),
      );
    }
  }

  #[tokio::test]
  async fn reconnecting_viewers_resume_from_their_offset() {
    let test = Test::new(Ring::CAPACITY).await;

    let mut viewer = test.viewer().await;

    viewer.watch(PANE).await.unwrap();

    viewer.snapshot(1, INITIAL, "foo").await;

    test.server.keys(b"bar");

    viewer.output(1, b"bar").await;

    within(viewer.reconnect(test.stream())).await.unwrap();

    test.server.keys(b"baz");

    viewer.output(4, b"baz").await;
  }

  #[tokio::test]
  async fn snapshots_do_not_tear_the_stream() {
    let test = Test::serve(
      TestServer::new(&[
        "sh",
        "-c",
        "stty -opost; i=0; while :; do echo $i; i=$((i+1)); done",
      ]),
      Ring::CAPACITY,
    )
    .await;

    let mut foo = test.raw().await;

    foo
      .send(ClientMessage::Watch {
        have: None,
        pane: PANE,
      })
      .await;

    let collector = tokio::spawn(async move {
      let mut streams = Vec::<Vec<u8>>::new();

      while streams.iter().map(Vec::len).sum::<usize>() < 1 << 19 {
        match foo.receive().await.unwrap() {
          ServerMessage::Output { data, .. } => {
            streams.last_mut().unwrap().extend(data);
          }
          ServerMessage::Snapshot { .. } => streams.push(Vec::new()),
          ServerMessage::Closed { .. } => panic!("closed"),
        }
      }

      streams
    });

    for _ in 0..20 {
      let mut bar = test.raw().await;

      bar
        .send(ClientMessage::Watch {
          have: None,
          pane: PANE,
        })
        .await;

      while !matches!(
        bar.receive().await.unwrap(),
        ServerMessage::Snapshot { .. }
      ) {}
    }

    for stream in within(collector).await.unwrap() {
      let stream = String::from_utf8(stream).unwrap();

      let lines = stream.split('\n').collect::<Vec<&str>>();

      let numbers = lines
        .get(1..lines.len() - 1)
        .unwrap_or_default()
        .iter()
        .map(|line| line.parse::<u64>().unwrap())
        .collect::<Vec<u64>>();

      for pair in numbers.windows(2) {
        assert_eq!(pair[0] + 1, pair[1]);
      }
    }
  }

  #[tokio::test]
  async fn tmux_exiting_closes_connections() {
    let server = TestServer::echo();

    let (client, updates) =
      within(Client::attach(Some(&server.socket()), "foo"))
        .await
        .unwrap();

    let (daemon, driver) = Daemon::new(client, updates);

    let (client, stream) = duplex(1024);

    let (exit, result, mut viewer) =
      tokio::join!(within(driver), within(daemon.serve(stream)), async {
        let viewer = Viewer::connect(client).await.unwrap();
        server.tmux(&["kill-server"]);
        viewer
      });

    exit.unwrap();

    assert_eq!(result.unwrap_err().to_string(), "daemon stopped",);

    assert_eq!(viewer.message().await, None);
  }

  #[tokio::test]
  async fn unwatched_panes_are_not_sent() {
    let test = Test::new(16).await;

    let mut raw = test.raw().await;

    raw
      .send(ClientMessage::Watch {
        have: Some(0),
        pane: PANE,
      })
      .await;

    raw.send(ClientMessage::Unwatch { pane: PANE }).await;

    raw
      .send(ClientMessage::Watch {
        have: None,
        pane: PaneId(1),
      })
      .await;

    assert_eq!(
      raw.receive().await,
      Some(ServerMessage::Closed { pane: PaneId(1) }),
    );

    test.server.keys(b"bar");

    test.buffered(3).await;

    raw
      .send(ClientMessage::Watch {
        have: Some(3),
        pane: PANE,
      })
      .await;

    test.server.keys(b"baz");

    assert_eq!(
      raw.receive().await,
      Some(ServerMessage::Output {
        data: b"baz".into(),
        offset: 3,
        pane: PANE,
      }),
    );
  }

  #[hegel::test(profile = "machine")]
  fn viewers_converge(tc: TestCase) {
    Machine::<Pipe>::check(tc);
  }

  #[hegel::test(profile = "netem")]
  #[ignore = "requires netem"]
  fn viewers_converge_under_netem(tc: TestCase) {
    Machine::<Wire>::check(tc);
  }

  #[tokio::test]
  async fn viewers_share_panes() {
    let test = Test::new(16).await;

    let mut foo = test.viewer().await;
    let mut bar = test.viewer().await;

    foo.watch(PANE).await.unwrap();

    foo.snapshot(1, INITIAL, "foo").await;

    bar.watch(PANE).await.unwrap();

    foo.snapshot(2, INITIAL, "foo").await;
    bar.snapshot(2, INITIAL, "foo").await;

    test.server.keys(b"bar");

    foo.output(2, b"bar").await;
    bar.output(2, b"bar").await;
  }
}

use super::*;

pub struct Daemon {
  pub(crate) changes: watch::Sender<()>,
  pub(crate) commands: mpsc::Sender<Command>,
  connections: AtomicU64,
  instance: u64,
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
        }
        Update::Notification(_) => continue,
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

  const SIZES: &[Size] = &[
    SMALL,
    Size {
      columns: 30,
      rows: 8,
    },
    Size {
      columns: 50,
      rows: 12,
    },
  ];

  struct Machine {
    claim: Option<Size>,
    daemon: Arc<Daemon>,
    desktop: u64,
    doubtful: BTreeSet<u64>,
    link: Option<Link>,
    record: PathBuf,
    runtime: Arc<Runtime>,
    server: TestServer,
    terminal: Terminal,
    typed: u64,
    unconfirmed: Vec<u64>,
    witness: Terminal,
  }

  impl Machine {
    async fn connect(&mut self, fresh: bool) {
      self.disconnect().await;

      let (link, stream) = Link::open(&self.daemon);

      if fresh {
        self.terminal = Terminal::connect(stream).await;
      } else {
        self.terminal.viewer.reconnect(stream).await.unwrap();
      }

      let viewer = &mut self.terminal.viewer;

      if let Some(size) = self.claim {
        viewer.claim(WINDOW, size).await.unwrap();
      } else {
        viewer.release(WINDOW).await.unwrap();
      }

      self.link = Some(link);
    }

    async fn disconnect(&mut self) {
      if let Some(link) = self.link.take() {
        link.cut().await;
      }

      self.doubtful.extend(self.unconfirmed.drain(..));
    }

    async fn key(&mut self) -> Vec<u8> {
      let key = format!("v{}.", self.typed).into_bytes();

      self.unconfirmed.push(self.typed);

      self.typed += 1;

      self.terminal.viewer.input(PANE, &key).await.unwrap();

      key
    }

    fn keys(record: &str, source: char) -> Vec<u64> {
      record
        .split_terminator('.')
        .filter_map(|key| key.strip_prefix(source))
        .map(|key| key.parse().unwrap())
        .collect()
    }

    fn run<T>(&mut self, f: impl AsyncFnOnce(&mut Self) -> T) -> T {
      let runtime = self.runtime.clone();

      runtime.block_on(async {
        timeout(Duration::from_secs(3), f(self)).await.unwrap()
      })
    }
  }

  #[hegel::state_machine]
  #[allow(clippy::needless_pass_by_value)]
  impl Machine {
    #[rule]
    fn claim(&mut self, tc: TestCase) {
      tc.assume(self.link.is_some());

      let size = tc.draw(generators::sampled_from(SIZES));

      self.claim = Some(size);

      self.run(async |machine| {
        machine.terminal.viewer.claim(WINDOW, size).await.unwrap();
      });
    }

    #[invariant]
    fn converges(&mut self, _tc: TestCase) {
      self.run(async |machine| {
        if machine.link.is_none() {
          machine.connect(false).await;
        }

        machine.link.as_ref().unwrap().resume();

        let marker = machine.key().await;

        let size = machine.claim.unwrap_or(LARGE);

        let deadline = Instant::now() + Duration::from_secs(2);

        let (record, screen) = loop {
          machine.terminal.drain().await;
          machine.witness.drain().await;

          let record = fs::read(&machine.record).unwrap_or_default();

          let screen = Screen::capture(&machine.server);

          if Instant::now() > deadline
            || record.ends_with(&marker)
              && screen.size == size
              && machine.terminal.screen() == screen
              && machine.witness.screen() == screen
          {
            break (record, screen);
          }
        };

        assert_eq!(screen.size, size);
        assert_eq!(machine.terminal.screen(), screen);
        assert_eq!(machine.witness.screen(), screen);

        assert!(record.ends_with(&machine.terminal.stream));
        assert!(record.ends_with(&machine.witness.stream));

        let record = String::from_utf8(record).unwrap();

        assert_eq!(
          Self::keys(&record, 'd'),
          (0..machine.desktop).collect::<Vec<u64>>(),
        );

        let keys = Self::keys(&record, 'v');

        assert_eq!(
          keys,
          (0..machine.typed)
            .filter(|key| {
              !machine.doubtful.contains(key) || keys.contains(key)
            })
            .collect::<Vec<u64>>(),
        );

        assert_eq!(
          machine
            .server
            .output(&["list-sessions", "-F", "#{session_name}"]),
          b"foo\n",
        );

        machine.unconfirmed.clear();
      });
    }

    #[rule]
    fn cut(&mut self, tc: TestCase) {
      tc.assume(self.link.is_some());

      self.run(async |machine| {
        machine.disconnect().await;

        while Screen::capture(&machine.server).size != LARGE {
          sleep(Duration::from_millis(1)).await;
        }
      });
    }

    #[rule]
    fn desktop(&mut self, _tc: TestCase) {
      self.server.keys(format!("d{}.", self.desktop).as_bytes());

      self.desktop += 1;
    }

    #[rule]
    fn read(&mut self, tc: TestCase) {
      tc.assume(self.link.is_some());

      self.run(async |machine| machine.terminal.drain().await);
    }

    #[rule]
    fn reconnect(&mut self, _tc: TestCase) {
      self.run(async |machine| machine.connect(false).await);
    }

    #[rule]
    fn release(&mut self, tc: TestCase) {
      tc.assume(self.link.is_some());

      self.claim = None;

      self.run(async |machine| {
        machine.terminal.viewer.release(WINDOW).await.unwrap();
      });
    }

    #[rule]
    fn restart(&mut self, _tc: TestCase) {
      self.run(async |machine| machine.connect(true).await);
    }

    #[rule]
    fn resume(&mut self, tc: TestCase) {
      tc.assume(self.link.is_some());

      self.link.as_ref().unwrap().resume();
    }

    #[rule]
    fn stall(&mut self, tc: TestCase) {
      tc.assume(self.link.is_some());

      let link = self.link.as_ref().unwrap();

      let budget = if tc.draw(generators::booleans()) {
        &link.down
      } else {
        &link.up
      };

      budget
        .send_replace(tc.draw(generators::integers::<usize>().max_value(64)));
    }

    #[rule]
    fn type_keys(&mut self, tc: TestCase) {
      tc.assume(self.link.is_some());

      let count =
        tc.draw(generators::integers::<u8>().min_value(1).max_value(4));

      self.run(async |machine| {
        for _ in 0..count {
          machine.key().await;
        }
      });
    }
  }

  struct Raw {
    reader: FrameReader<ReadHalf<DuplexStream>>,
    writer: FrameWriter<WriteHalf<DuplexStream>>,
  }

  impl Raw {
    async fn connect(daemon: &Arc<Daemon>) -> Self {
      let mut raw = Self::open(daemon);

      assert_eq!(
        within(Hello::connect(&mut raw.reader, &mut raw.writer))
          .await
          .unwrap(),
        daemon.instance,
      );

      raw
    }

    fn open(daemon: &Arc<Daemon>) -> Self {
      let (reader, writer) = split(stream(daemon));

      Self {
        reader: FrameReader::new(reader),
        writer: FrameWriter::new(writer),
      }
    }

    async fn receive(&mut self) -> Option<ServerMessage> {
      within(self.reader.receive()).await.unwrap()
    }

    async fn send(&mut self, message: ClientMessage) {
      self.writer.send(&message).await.unwrap();
    }
  }

  async fn buffered(daemon: &Daemon, end: u64) {
    within(async {
      let mut changes = daemon.changes.subscribe();

      while daemon.state.lock().await.pane(PANE).end() != end {
        changes.changed().await.unwrap();
      }
    })
    .await;
  }

  async fn connect(daemon: &Arc<Daemon>) -> Viewer<DuplexStream> {
    within(Viewer::connect(stream(daemon))).await.unwrap()
  }

  async fn daemon(server: &TestServer, capacity: usize) -> Arc<Daemon> {
    let (client, updates) =
      within(Client::attach(Some(&server.socket()), "foo"))
        .await
        .unwrap();

    let (daemon, driver) = Daemon::with_capacity(client, updates, capacity);

    tokio::spawn(driver);

    daemon
  }

  async fn next(viewer: &mut Viewer<DuplexStream>) -> Option<ServerMessage> {
    within(viewer.next()).await.unwrap()
  }

  async fn output(
    viewer: &mut Viewer<DuplexStream>,
    offset: u64,
    expected: &[u8],
  ) {
    let mut received = Vec::new();

    while received.len() < expected.len() {
      let Some(ServerMessage::Output {
        data,
        offset: start,
        pane: PANE,
      }) = next(viewer).await
      else {
        panic!("expected output");
      };

      assert_eq!(start, offset + received.len() as u64);

      received.extend(data);
    }

    assert_eq!(received, expected);
  }

  async fn resized(
    viewer: &mut Viewer<DuplexStream>,
    offset: u64,
    size: Size,
    expected: &str,
  ) {
    let Some(ServerMessage::Snapshot {
      data,
      offset: start,
      pane: PANE,
      size: actual,
    }) = next(viewer).await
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

  async fn restored(
    viewer: &mut Viewer<DuplexStream>,
    offset: u64,
    expected: &str,
  ) {
    resized(
      viewer,
      offset,
      Size {
        columns: 40,
        rows: 10,
      },
      expected,
    )
    .await;
  }

  fn stream(daemon: &Arc<Daemon>) -> DuplexStream {
    let (client, server) = duplex(1 << 16);

    let daemon = daemon.clone();

    tokio::spawn(async move { daemon.serve(server).await });

    client
  }

  #[tokio::test]
  async fn claims_on_missing_windows_are_ignored() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 16).await;

    let mut viewer = connect(&daemon).await;

    viewer.watch(PANE).await.unwrap();

    restored(&mut viewer, 1, "foo").await;

    viewer.claim(WindowId(1), SMALL).await.unwrap();

    resized(&mut viewer, 3, LARGE, "foo").await;

    viewer.input(PANE, b"bar").await.unwrap();

    output(&mut viewer, 3, b"bar").await;
  }

  #[tokio::test]
  async fn claims_resize_the_window() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 16).await;

    let mut viewer = connect(&daemon).await;

    viewer.watch(PANE).await.unwrap();

    restored(&mut viewer, 1, "foo").await;

    viewer.claim(WINDOW, SMALL).await.unwrap();

    resized(&mut viewer, 3, SMALL, "foo").await;

    viewer.release(WINDOW).await.unwrap();

    resized(&mut viewer, 5, LARGE, "foo").await;
  }

  #[tokio::test]
  async fn disconnecting_releases_claims() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 16).await;

    let mut foo = connect(&daemon).await;
    let mut bar = connect(&daemon).await;

    bar.watch(PANE).await.unwrap();

    restored(&mut bar, 1, "foo").await;

    foo.claim(WINDOW, SMALL).await.unwrap();

    resized(&mut bar, 3, SMALL, "foo").await;

    drop(foo);

    resized(&mut bar, 5, LARGE, "foo").await;
  }

  #[tokio::test]
  async fn input_reaches_the_pane() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 1 << 16).await;

    let mut viewer = connect(&daemon).await;

    viewer.watch(PANE).await.unwrap();

    restored(&mut viewer, 1, "foo").await;

    let data = (0..=u8::MAX).cycle().take(3000).collect::<Vec<u8>>();

    viewer.input(PANE, &data).await.unwrap();
    viewer.input(PANE, b"").await.unwrap();
    viewer.input(PANE, b"bar").await.unwrap();

    output(&mut viewer, 1, &[data.as_slice(), b"bar"].concat()).await;
  }

  #[tokio::test]
  async fn input_to_missing_panes_closes_them() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 16).await;

    let mut viewer = connect(&daemon).await;

    viewer.input(PaneId(1), b"foo").await.unwrap();

    within(async {
      let mut changes = daemon.changes.subscribe();

      while !daemon.state.lock().await.pane(PaneId(1)).closed() {
        changes.changed().await.unwrap();
      }
    })
    .await;
  }

  #[tokio::test]
  async fn lagging_viewers_are_sent_a_snapshot() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 4).await;

    let mut viewer = connect(&daemon).await;

    viewer.watch(PANE).await.unwrap();

    restored(&mut viewer, 1, "foo").await;

    server.keys(b"barbaz");

    buffered(&daemon, 7).await;

    within(viewer.reconnect(stream(&daemon))).await.unwrap();

    restored(&mut viewer, 8, "foobarbaz").await;
  }

  #[tokio::test]
  async fn missing_panes_are_closed() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 16).await;

    let mut viewer = connect(&daemon).await;

    viewer.watch(PaneId(1)).await.unwrap();

    assert_eq!(
      next(&mut viewer).await,
      Some(ServerMessage::Closed { pane: PaneId(1) }),
    );
  }

  #[tokio::test]
  async fn reconnecting_viewers_resume_from_their_offset() {
    let server = TestServer::echo();

    let daemon = daemon(&server, Ring::CAPACITY).await;

    let mut viewer = connect(&daemon).await;

    viewer.watch(PANE).await.unwrap();

    restored(&mut viewer, 1, "foo").await;

    server.keys(b"bar");

    output(&mut viewer, 1, b"bar").await;

    within(viewer.reconnect(stream(&daemon))).await.unwrap();

    server.keys(b"baz");

    output(&mut viewer, 4, b"baz").await;
  }

  #[tokio::test]
  async fn snapshots_do_not_tear_the_stream() {
    let server = TestServer::new(&[
      "sh",
      "-c",
      "stty -opost; i=0; while :; do echo $i; i=$((i+1)); done",
    ]);

    let daemon = daemon(&server, Ring::CAPACITY).await;

    let mut foo = Raw::connect(&daemon).await;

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
      let mut bar = Raw::connect(&daemon).await;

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

    assert_eq!(next(&mut viewer).await, None);
  }

  #[tokio::test]
  async fn unwatched_panes_are_not_sent() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 16).await;

    let mut raw = Raw::connect(&daemon).await;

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

    server.keys(b"bar");

    buffered(&daemon, 3).await;

    raw
      .send(ClientMessage::Watch {
        have: Some(3),
        pane: PANE,
      })
      .await;

    server.keys(b"baz");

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
    let runtime = Arc::new(
      runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap(),
    );

    let server = TestServer::echo();

    let record = server.socket().with_file_name("record");

    server.tmux(&[
      "pipe-pane",
      "-t",
      "%0",
      "-o",
      &format!("cat > '{}'", record.display()),
    ]);

    let capacity = tc.draw(generators::sampled_from(&[64, Ring::CAPACITY]));

    let (daemon, link, terminal, witness) = runtime.block_on(async {
      let daemon = daemon(&server, capacity).await;

      let (link, viewer) = Link::open(&daemon);

      let mut terminal = Terminal::connect(viewer).await;

      terminal.viewer.claim(WINDOW, SMALL).await.unwrap();
      terminal.viewer.release(WINDOW).await.unwrap();

      let witness = Terminal::connect(stream(&daemon)).await;

      (daemon, link, terminal, witness)
    });

    hegel::stateful::machine(Machine {
      claim: None,
      daemon,
      desktop: 0,
      doubtful: BTreeSet::new(),
      link: Some(link),
      record,
      runtime,
      server,
      terminal,
      typed: 0,
      unconfirmed: Vec::new(),
      witness,
    })
    .run(tc);
  }

  #[tokio::test]
  async fn viewers_share_panes() {
    let server = TestServer::echo();

    let daemon = daemon(&server, 16).await;

    let mut foo = connect(&daemon).await;
    let mut bar = connect(&daemon).await;

    foo.watch(PANE).await.unwrap();

    restored(&mut foo, 1, "foo").await;

    bar.watch(PANE).await.unwrap();

    restored(&mut foo, 2, "foo").await;
    restored(&mut bar, 2, "foo").await;

    server.keys(b"bar");

    output(&mut foo, 2, b"bar").await;
    output(&mut bar, 2, b"bar").await;
  }
}

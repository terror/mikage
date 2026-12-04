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
  async fn close(&self, pane: PaneId) {
    self.state.lock().await.pane(pane).close();
    self.changes.send_replace(());
  }

  fn completed(result: Result<(), mikage_tmux::Error>) -> Result<bool> {
    match result {
      Err(mikage_tmux::Error::Command { .. }) => Ok(false),
      result => {
        result?;
        Ok(true)
      }
    }
  }

  async fn drive(
    self: Arc<Self>,
    client: Client,
    updates: mpsc::UnboundedReceiver<Result<Update, mikage_tmux::Error>>,
    commands: mpsc::Receiver<Command>,
    snapshots: mpsc::UnboundedReceiver<PaneId>,
  ) -> Result {
    let result = tokio::select! {
      result = self.pump(updates) => result,
      result = self.request(&client, commands, snapshots) => result,
    };

    self.state.lock().await.closed = true;

    self.changes.send_replace(());

    result
  }

  async fn execute(&self, client: &Client, command: Command) -> Result {
    match command {
      Command::Claim {
        connection,
        size,
        window,
      } => {
        let size = self.state.lock().await.claim(connection, window, size);

        Self::completed(Self::resize(client, window, size).await)?;
      }
      Command::Disconnect { connection } => {
        let claims = self.state.lock().await.disconnect(connection);

        for (window, size) in claims {
          Self::completed(Self::resize(client, window, size).await)?;
        }
      }
      Command::Input { data, pane } => {
        if !Self::completed(Self::input(client, pane, &data).await)? {
          self.close(pane).await;
        }
      }
    }

    Ok(())
  }

  async fn input(
    client: &Client,
    pane: PaneId,
    data: &[u8],
  ) -> Result<(), mikage_tmux::Error> {
    for chunk in data.chunks(INPUT_CHUNK) {
      client
        .command(&format!(
          "send-keys -t {} -H {}",
          mikage_tmux::PaneId(pane.0),
          chunk
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<String>>()
            .join(" "),
        ))
        .await?;
    }

    Ok(())
  }

  pub fn new(
    client: Client,
    updates: mpsc::UnboundedReceiver<Result<Update, mikage_tmux::Error>>,
  ) -> (Arc<Self>, impl Future<Output = Result>) {
    Self::with_capacity(client, updates, RING_CAPACITY)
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
        ) => state.pane(PaneId(pane.0)).output(&data),
        Update::Notification(Notification::LayoutChange { layout, .. }) => {
          for (pane, (columns, rows)) in layout.parse::<Layout>()?.0 {
            state.pane(PaneId(pane.0)).resize(Size { columns, rows });
          }
        }
        Update::Notification(_) => continue,
        Update::Snapshot(snapshot) => {
          state.pane(PaneId(snapshot.pane.0)).snapshot(
            Size {
              columns: snapshot.columns,
              rows: snapshot.rows,
            },
            snapshot.data,
          );
        }
      }

      self.changes.send_replace(());
    }

    Ok(())
  }

  async fn request(
    &self,
    client: &Client,
    mut commands: mpsc::Receiver<Command>,
    mut snapshots: mpsc::UnboundedReceiver<PaneId>,
  ) -> Result {
    loop {
      tokio::select! {
        Some(command) = commands.recv() => {
          self.execute(client, command).await?;
        }
        Some(pane) = snapshots.recv() => {
          let result = client.snapshot(mikage_tmux::PaneId(pane.0)).await;

          if !Self::completed(result)? {
            self.close(pane).await;
          }
        }
        else => return Ok(()),
      }
    }
  }

  async fn resize(
    client: &Client,
    window: WindowId,
    size: Option<Size>,
  ) -> Result<(), mikage_tmux::Error> {
    let size =
      size.map_or_default(|size| format!("{}x{}", size.columns, size.rows));

    client
      .command(&format!(
        "refresh-client -C {}:{size}",
        mikage_tmux::WindowId(window.0),
      ))
      .await?;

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
      id: self.connections.fetch_add(1, Ordering::Relaxed),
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
    let (commands, receiver) = mpsc::channel(COMMAND_QUEUE);

    let (snapshots, requests) = mpsc::unbounded_channel();

    let daemon = Arc::new(Self {
      changes: watch::Sender::new(()),
      commands,
      connections: AtomicU64::new(0),
      instance: RandomState::new().hash_one(()),
      snapshots,
      state: Mutex::new(State {
        capacity,
        claims: BTreeMap::new(),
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

    let daemon = daemon(&server, RING_CAPACITY).await;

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

    let daemon = daemon(&server, RING_CAPACITY).await;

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

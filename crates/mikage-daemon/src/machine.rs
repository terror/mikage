use super::*;

pub(crate) struct Machine<L: Link> {
  claim: Option<Size>,
  daemon: Arc<Daemon>,
  desktop: u64,
  doubtful: BTreeSet<u64>,
  driver: JoinHandle<Result>,
  record: PathBuf,
  runtime: Arc<Runtime>,
  server: TestServer,
  terminal: Terminal<L>,
  typed: u64,
  unconfirmed: Vec<u64>,
  witness: Terminal<Pipe>,
}

impl<L: Link> Machine<L> {
  const SIZE: Size = Size {
    columns: 80,
    rows: 24,
  };

  const SIZES: &[Size] = &[
    Size {
      columns: 20,
      rows: 5,
    },
    Size {
      columns: 30,
      rows: 8,
    },
    Size {
      columns: 50,
      rows: 12,
    },
  ];

  const WINDOW: WindowId = WindowId(0);

  pub(crate) fn check(tc: TestCase) {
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

    let (daemon, driver, terminal, witness) = runtime.block_on(within(async {
      let (client, updates) =
        Client::attach(Some(&server.socket()), "foo").await.unwrap();

      let (daemon, driver) = Daemon::with_capacity(client, updates, capacity);

      let driver = tokio::spawn(driver);

      let mut terminal = Terminal::connect(&daemon).await;

      let viewer = &mut terminal.viewer;

      viewer.claim(Self::WINDOW, Self::SIZES[0]).await.unwrap();
      viewer.release(Self::WINDOW).await.unwrap();

      let witness = Terminal::connect(&daemon).await;

      (daemon, driver, terminal, witness)
    }));

    hegel::stateful::machine(Self {
      claim: None,
      daemon,
      desktop: 0,
      doubtful: BTreeSet::new(),
      driver,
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

  async fn connect(&mut self, fresh: bool) {
    self.disconnect().await;

    if fresh {
      self.terminal = Terminal::connect(&self.daemon).await;
    } else {
      self.terminal.reconnect(&self.daemon).await;
    }

    let viewer = &mut self.terminal.viewer;

    if let Some(size) = self.claim {
      viewer.claim(Self::WINDOW, size).await.unwrap();
    } else {
      viewer.release(Self::WINDOW).await.unwrap();
    }
  }

  fn connected(&self) -> bool {
    self.terminal.link.is_some()
  }

  async fn disconnect(&mut self) {
    self.terminal.disconnect().await;

    self.doubtful.extend(self.unconfirmed.drain(..));
  }

  async fn key(&mut self) -> Vec<u8> {
    let key = format!("v{}.", self.typed).into_bytes();

    self.unconfirmed.push(self.typed);

    self.typed += 1;

    self
      .terminal
      .viewer
      .input(Terminal::<L>::PANE, &key)
      .await
      .unwrap();

    key
  }

  fn keys(record: &str, source: char) -> Vec<u64> {
    record
      .split_terminator('.')
      .filter_map(|key| key.strip_prefix(source))
      .map(|key| key.parse().unwrap())
      .collect()
  }

  fn link(&self) -> &L {
    self.terminal.link.as_ref().unwrap()
  }

  fn run<T>(&mut self, f: impl AsyncFnOnce(&mut Self) -> T) -> T {
    let runtime = self.runtime.clone();

    runtime
      .block_on(async { timeout(L::PATIENCE * 3 / 2, f(self)).await.unwrap() })
  }
}

#[hegel::state_machine]
#[allow(clippy::needless_pass_by_value)]
impl<L: Link> Machine<L> {
  #[rule]
  fn claim(&mut self, tc: TestCase) {
    tc.assume(self.connected());

    let size = tc.draw(generators::sampled_from(Self::SIZES));

    self.claim = Some(size);

    self.run(async |machine| {
      let viewer = &mut machine.terminal.viewer;

      viewer.claim(Self::WINDOW, size).await.unwrap();
    });
  }

  #[invariant]
  fn converges(&mut self, _tc: TestCase) {
    self.run(async |machine| {
      if !machine.connected() {
        machine.connect(false).await;
      }

      machine.link().heal();

      let marker = machine.key().await;

      let size = machine.claim.unwrap_or(Self::SIZE);

      let deadline = Instant::now() + L::PATIENCE;

      let (record, screen) = loop {
        machine.terminal.drain().await;
        machine.witness.drain().await;

        let record = fs::read(&machine.record).unwrap_or_default();

        let screen = Screen::capture(&machine.server);

        if machine.driver.is_finished()
          || Instant::now() > deadline
          || record.ends_with(&marker)
            && screen.size == size
            && machine.terminal.screen() == screen
            && machine.witness.screen() == screen
        {
          break (record, screen);
        }
      };

      assert!(!machine.driver.is_finished());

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
          .filter(|key| !machine.doubtful.contains(key) || keys.contains(key))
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
    tc.assume(self.connected());

    self.run(async |machine| {
      machine.disconnect().await;

      while Screen::capture(&machine.server).size != Self::SIZE {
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
  fn heal(&mut self, tc: TestCase) {
    tc.assume(self.connected());

    self.link().heal();
  }

  #[rule]
  fn impair(&mut self, tc: TestCase) {
    tc.assume(self.connected());

    self.link().impair(&tc);
  }

  #[rule]
  fn read(&mut self, tc: TestCase) {
    tc.assume(self.connected());

    self.run(async |machine| machine.terminal.drain().await);
  }

  #[rule]
  fn reconnect(&mut self, _tc: TestCase) {
    self.run(async |machine| machine.connect(false).await);
  }

  #[rule]
  fn release(&mut self, tc: TestCase) {
    tc.assume(self.connected());

    self.claim = None;

    self.run(async |machine| {
      let viewer = &mut machine.terminal.viewer;

      viewer.release(Self::WINDOW).await.unwrap();
    });
  }

  #[rule]
  fn restart(&mut self, _tc: TestCase) {
    self.run(async |machine| machine.connect(true).await);
  }

  #[rule]
  fn type_keys(&mut self, tc: TestCase) {
    tc.assume(self.connected());

    let count = tc.draw(generators::integers::<u8>().min_value(1).max_value(4));

    self.run(async |machine| {
      for _ in 0..count {
        machine.key().await;
      }
    });
  }
}

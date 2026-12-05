use super::*;

const OWNER: &str = r#"{"Node": {}, "UserProfile": {"ID": 1}}"#;

const STATUS: &str = indoc! {r#"
  {
    "Self": {
      "TailscaleIPs": ["127.0.0.1"],
      "UserID": 1
    }
  }
"#};

struct Log(Lines<BufReader<ChildStderr>>);

struct Test {
  server: TestServer,
  socket: PathBuf,
  tailscale: TestTailscale,
}

impl Log {
  async fn line(&mut self) -> String {
    let line = within(self.0.next_line()).await.unwrap().unwrap();

    let (timestamp, message) = line.split_once(' ').unwrap();

    assert!(
      Regex::new("^[0-9-]+T[0-9:.]+Z$")
        .unwrap()
        .is_match(timestamp),
      "{line}",
    );

    message.into()
  }

  fn new(child: &mut Child) -> Self {
    Self(BufReader::new(child.stderr.take().unwrap()).lines())
  }
}

impl Test {
  fn command(&self, session: &str) -> Command {
    let mut command = Command::new(executable_path("mikage"));

    command
      .args(["serve", "--session", session, "--socket"])
      .arg(&self.socket)
      .arg("--tmux-socket")
      .arg(self.server.socket())
      .env_remove("RUST_BACKTRACE")
      .env_remove("RUST_LIB_BACKTRACE")
      .kill_on_drop(true)
      .stderr(Stdio::piped());

    command
  }

  async fn connect(&self) -> UnixStream {
    within(async {
      loop {
        if let Ok(stream) = UnixStream::connect(&self.socket).await {
          return stream;
        }

        sleep(Duration::from_millis(5)).await;
      }
    })
    .await
  }

  async fn exit(&self, child: Child) -> Output {
    let output = within(child.wait_with_output()).await.unwrap();

    assert!(!self.socket.exists());

    output
  }

  async fn listen(&self) -> (Child, Log, SocketAddr) {
    let mut child = self.tailnet().spawn().unwrap();

    let mut log = Log::new(&mut child);

    assert_eq!(
      log.line().await,
      format!(
        " INFO mikage::subcommand::serve: listening path={}",
        self.socket.display(),
      ),
    );

    let address = log
      .line()
      .await
      .strip_prefix(" INFO mikage::subcommand::serve: listening address=")
      .unwrap()
      .parse()
      .unwrap();

    (child, log, address)
  }

  fn new() -> Self {
    let server = TestServer::echo();

    let socket = server.socket().with_file_name("mikage");

    Self {
      server,
      socket,
      tailscale: TestTailscale::default(),
    }
  }

  fn serve(&self) -> Child {
    self.command("foo").spawn().unwrap()
  }

  fn tailnet(&self) -> Command {
    let mut command = self.command("foo");

    command
      .args(["--tailnet", "--port", "0", "--tailscale"])
      .arg(self.tailscale.program());

    command
  }
}

#[tokio::test]
async fn bind_failures_are_reported() {
  let test = Test::new();

  let _child = test.serve();

  test.connect().await;

  let output = within(test.command("foo").env("RUST_BACKTRACE", "1").output())
    .await
    .unwrap();

  assert!(!output.status.success());

  let stderr = String::from_utf8(output.stderr).unwrap();

  assert!(
    Regex::new(&format!(
      "(?s)^error: failed to bind `{}`\n       └─ Address already in use \
       \\(os error [0-9]+\\)\n\nbacktrace:\n.+\n$",
      regex::escape(test.socket.to_str().unwrap()),
    ))
    .unwrap()
    .is_match(&stderr),
    "{stderr}",
  );

  Viewer::connect(test.connect().await).await.unwrap();
}

#[tokio::test]
async fn connection_errors_are_logged() {
  let test = Test::new();

  let mut child = test.serve();

  let mut log = Log::new(&mut child);

  test.connect().await;

  assert_eq!(
    log.line().await,
    format!(
      " INFO mikage::subcommand::serve: listening path={}",
      test.socket.display(),
    ),
  );

  assert_eq!(
    log.line().await,
    " WARN mikage::subcommand::serve: connection failed error=connection \
     closed",
  );
}

#[tokio::test]
async fn missing_sessions_are_reported() {
  let test = Test::new();

  let output = test.exit(test.command("bar").spawn().unwrap()).await;

  assert!(!output.status.success());

  assert_eq!(
    String::from_utf8(output.stderr).unwrap(),
    "error: tmux command failed: can't find session: bar\n",
  );
}

#[tokio::test]
async fn panes_are_served() {
  let test = Test::new();

  let child = test.serve();

  let mut viewer = Viewer::connect(test.connect().await).await.unwrap();

  assert_eq!(
    test.socket.metadata().unwrap().permissions().mode() & 0o777,
    0o600,
  );

  viewer.watch(PaneId(0)).await.unwrap();

  let Some(ServerMessage::Snapshot {
    offset: 1,
    pane: PaneId(0),
    size: Size {
      columns: 40,
      rows: 10,
    },
    ..
  }) = within(viewer.next()).await.unwrap()
  else {
    panic!("expected snapshot");
  };

  viewer.input(PaneId(0), b"bar").await.unwrap();

  assert_eq!(
    within(viewer.next()).await.unwrap(),
    Some(ServerMessage::Output {
      data: b"bar".into(),
      offset: 1,
      pane: PaneId(0),
    }),
  );

  test.server.tmux(&["kill-server"]);

  assert!(test.exit(child).await.status.success());
}

#[tokio::test]
async fn signals_stop_the_daemon() {
  for signal in ["INT", "TERM"] {
    let test = Test::new();

    let child = test.serve();

    test.connect().await;

    assert!(
      Command::new("sh")
        .args(["-c", &format!("kill -{signal} {}", child.id().unwrap())])
        .status()
        .await
        .unwrap()
        .success()
    );

    assert!(test.exit(child).await.status.success());
  }
}

#[tokio::test]
async fn stale_sockets_are_replaced() {
  let test = Test::new();

  let mut child = test.serve();

  test.connect().await;

  child.kill().await.unwrap();

  assert!(test.socket.exists());

  let _child = test.serve();

  Viewer::connect(test.connect().await).await.unwrap();
}

#[tokio::test]
async fn tailnet_owners_are_served() {
  let test = Test::new();

  test.tailscale.reply("status", STATUS);
  test.tailscale.reply("whois", OWNER);

  let (_child, _log, address) = test.listen().await;

  let stream = within(TcpStream::connect(address)).await.unwrap();

  let caller = stream.local_addr().unwrap();

  let mut viewer = within(Viewer::connect(stream)).await.unwrap();

  viewer.watch(PaneId(0)).await.unwrap();

  let Some(ServerMessage::Snapshot {
    offset: 1,
    pane: PaneId(0),
    size: Size {
      columns: 40,
      rows: 10,
    },
    ..
  }) = within(viewer.next()).await.unwrap()
  else {
    panic!("expected snapshot");
  };

  assert_eq!(
    test.tailscale.calls(),
    [
      "status --json --peers=false".into(),
      format!("whois --json {caller}"),
    ],
  );
}

#[tokio::test]
async fn tailnet_requires_an_address() {
  let test = Test::new();

  for (status, expected) in [
    (
      None,
      "^error: `tailscale status --json --peers=false` failed: peer not \
       found\n$",
    ),
    (
      Some(r#"{"Self": {"TailscaleIPs": null, "UserID": 1}}"#),
      "^error: tailscale has no IPv4 address\n$",
    ),
    (
      Some(r#"{"Self": {"TailscaleIPs": ["192.0.2.1"], "UserID": 1}}"#),
      "^error: failed to bind `192\\.0\\.2\\.1:0`\n       └─ .+ \\(os error \
       [0-9]+\\)\n$",
    ),
  ] {
    if let Some(status) = status {
      test.tailscale.reply("status", status);
    }

    let output = test.exit(test.tailnet().spawn().unwrap()).await;

    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).unwrap();

    assert!(Regex::new(expected).unwrap().is_match(&stderr), "{stderr}");
  }
}

#[tokio::test]
async fn tailnet_strangers_are_rejected() {
  let test = Test::new();

  test.tailscale.reply("status", STATUS);

  let (_child, mut log, address) = test.listen().await;

  for (whois, expected) in [
    (
      None,
      "rejected unidentified caller address={caller} error=`tailscale whois \
       --json {caller}` failed: peer not found",
    ),
    (
      Some(r#"{"Node": {}, "UserProfile": {"ID": 2}}"#),
      "rejected stranger address={caller}",
    ),
    (
      Some(r#"{"Node": {"Tags": ["tag:foo"]}, "UserProfile": {"ID": 1}}"#),
      "rejected stranger address={caller}",
    ),
    (
      Some("foo"),
      "rejected unidentified caller address={caller} error=failed to parse \
       output of `tailscale whois --json {caller}`",
    ),
  ] {
    if let Some(whois) = whois {
      test.tailscale.reply("whois", whois);
    }

    let mut stream = within(TcpStream::connect(address)).await.unwrap();

    let caller = stream.local_addr().unwrap();

    let mut received = Vec::new();

    within(stream.read_to_end(&mut received)).await.unwrap();

    assert_eq!(received, b"");

    assert_eq!(
      log.line().await,
      format!(
        " WARN mikage::tailnet: {}",
        expected.replace("{caller}", &caller.to_string()),
      ),
    );
  }

  test.tailscale.reply("whois", OWNER);

  within(Viewer::connect(
    within(TcpStream::connect(address)).await.unwrap(),
  ))
  .await
  .unwrap();
}

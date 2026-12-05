use super::*;

struct Test {
  server: TestServer,
  socket: PathBuf,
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

  fn new() -> Self {
    let server = TestServer::echo();

    let socket = server.socket().with_file_name("mikage");

    Self { server, socket }
  }

  fn serve(&self) -> Child {
    self.command("foo").spawn().unwrap()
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

  test.connect().await;

  let line = within(
    BufReader::new(child.stderr.take().unwrap())
      .lines()
      .next_line(),
  )
  .await
  .unwrap()
  .unwrap();

  assert!(
    Regex::new(
      "^[0-9-]+T[0-9:.]+Z  WARN mikage::subcommand::serve: connection failed \
       error=connection closed$",
    )
    .unwrap()
    .is_match(&line),
    "{line}",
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

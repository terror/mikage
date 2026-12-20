use super::*;

pub(crate) struct Server {
  _dir: TempDir,
  _port: File,
  pub(crate) address: String,
  child: Child,
  data: PathBuf,
  log: PathBuf,
  pub(crate) repository: PathBuf,
}

impl Server {
  const PORT: u16 = 20000;

  const PORTS: u16 = 12000;

  pub(crate) fn failure(&self, args: &[&str]) -> String {
    let output = self.output(args);

    assert!(
      !output.status.success(),
      "{}",
      String::from_utf8(output.stdout).unwrap(),
    );

    String::from_utf8(output.stderr).unwrap()
  }

  fn git(repository: &Path, args: &[&str]) {
    assert!(
      Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(args)
        .status()
        .unwrap()
        .success()
    );
  }

  pub(crate) fn launch(
    &self,
    events: &Value,
    duration: f64,
  ) -> (Child, PathBuf) {
    let ui =
      Path::new(env!("CARGO_BIN_EXE_mikage")).with_file_name("mikage-ui");

    assert!(ui.exists(), "build mikage-ui first with `just e2e`");

    let script = self.log.with_file_name("script.json");

    let tree = self.log.with_file_name("tree.json");

    fs::write(&script, events.to_string()).unwrap();

    let child = Command::new(ui)
      .env("MIKAGE_ADDRESS", &self.address)
      .env("MIKAGE_CONFIG", &self.data)
      .env("MIKAGE_DATA", &self.data)
      .env("SHELL", "/bin/sh")
      .arg("--realtime")
      .arg("--script")
      .arg(&script)
      .args(["--duration", &duration.to_string(), "--size", "1280x720"])
      .arg("--tree")
      .arg(&tree)
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .unwrap();

    (child, tree)
  }

  pub(crate) fn mark(child: &mut Child, name: &str) {
    let mut stdout = BufReader::new(child.stdout.take().unwrap());

    let prefix = format!("rune-mark {name} ");

    let mut line = String::new();

    while !line.starts_with(&prefix) {
      line.clear();

      assert_ne!(
        stdout.read_line(&mut line).unwrap(),
        0,
        "the app exited before mark `{name}`",
      );
    }

    child.stdout = Some(stdout.into_inner());
  }

  pub(crate) fn mikage(&self, args: &[&str]) -> String {
    let output = self.output(args);

    assert!(
      output.status.success(),
      "{}",
      String::from_utf8(output.stderr).unwrap(),
    );

    String::from_utf8(output.stdout).unwrap()
  }

  pub(crate) fn new() -> Self {
    let dir = TempDir::new().unwrap();

    let root = dir.path().canonicalize().unwrap();

    let data = root.join("data");

    let repository = root.join("repository");

    fs::create_dir(&data).unwrap();

    fs::create_dir(&repository).unwrap();

    Self::git(&repository, &["init", "-q"]);

    Self::git(
      &repository,
      &[
        "-c",
        "user.name=foo",
        "-c",
        "user.email=foo@bar",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "foo",
      ],
    );

    fs::write(
      data.join("harnesses.toml"),
      [
        "antigravity",
        "claude-code",
        "codex",
        "cursor",
        "fx",
        "kiro",
        "opencode",
        "pi",
      ]
      .iter()
      .map(|name| {
        format!(
          "[{name}]\nargs = ['{}']\nprogram = 'sh'\n",
          Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fake-agent.sh")
            .display(),
        )
      })
      .collect::<Vec<String>>()
      .join("\n"),
    )
    .unwrap();

    let log = root.join("log");

    let (port, reservation) = Self::reserve();

    let (address, child) =
      Self::serve(&data, &log, &format!("127.0.0.1:{port}"));

    Self {
      _dir: dir,
      _port: reservation,
      address,
      child,
      data,
      log,
      repository,
    }
  }

  fn output(&self, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mikage"))
      .arg("--data")
      .arg(&self.data)
      .args(args)
      .current_dir(&self.repository)
      .output()
      .unwrap()
  }

  pub(crate) fn poll<T>(&self, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();

    loop {
      if let Some(value) = f() {
        return value;
      }

      assert!(
        start.elapsed() < Duration::from_secs(8),
        "{}",
        fs::read_to_string(&self.log).unwrap(),
      );

      std::thread::sleep(Duration::from_millis(10));
    }
  }

  fn reserve() -> (u16, File) {
    let dir = std::env::temp_dir().join("mikage-test-ports");

    fs::create_dir_all(&dir).unwrap();

    (0..Self::PORTS)
      .map(|offset| {
        Self::PORT
          + u16::try_from(
            (std::process::id() + u32::from(offset)) % u32::from(Self::PORTS),
          )
          .unwrap()
      })
      .find_map(|port| {
        let reservation = File::create(dir.join(port.to_string())).unwrap();

        (reservation.try_lock().is_ok()
          && TcpListener::bind(("127.0.0.1", port)).is_ok())
        .then_some((port, reservation))
      })
      .expect("no free port to reserve")
  }

  pub(crate) fn restart(&mut self) {
    self.child.kill().unwrap();

    self.child.wait().unwrap();

    (self.address, self.child) =
      Self::serve(&self.data, &self.log, &self.address);
  }

  pub(crate) fn running(pid: &str) -> bool {
    Command::new("kill")
      .args(["-0", pid])
      .stderr(Stdio::null())
      .status()
      .unwrap()
      .success()
  }

  fn serve(data: &Path, log: &Path, address: &str) -> (String, Child) {
    let child = Command::new(env!("CARGO_BIN_EXE_mikage"))
      .arg("--data")
      .arg(data)
      .args([
        "serve",
        "--address",
        address,
        "--mcp-address",
        "127.0.0.1:0",
      ])
      .stdout(Stdio::null())
      .stderr(File::create(log).unwrap())
      .spawn()
      .unwrap();

    let start = Instant::now();

    let address = loop {
      let log = fs::read_to_string(log).unwrap();

      if log.contains("serving MCP on") {
        break log
          .lines()
          .find_map(|line| line.strip_prefix("listening on ws://"))
          .unwrap()
          .to_owned();
      }

      assert!(start.elapsed() < Duration::from_secs(10), "{log}");

      std::thread::sleep(Duration::from_millis(10));
    };

    (address, child)
  }

  pub(crate) fn settings(&self) -> Value {
    serde_json::from_str(
      &fs::read_to_string(self.data.join("settings.json")).unwrap(),
    )
    .unwrap()
  }

  pub(crate) fn show(&self, thread: &str, last: &str) -> String {
    self.until(thread, &format!("{last}\n"))
  }

  pub(crate) fn spawn(&self, args: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_mikage"))
      .arg("--data")
      .arg(&self.data)
      .args(self.thread_args(args))
      .stdout(Stdio::piped())
      .spawn()
      .unwrap()
  }

  pub(crate) fn thread(&self, args: &[&str]) -> String {
    self.mikage(&self.thread_args(args))
  }

  fn thread_args<'a>(&'a self, args: &[&'a str]) -> Vec<&'a str> {
    ["thread", "--server", &self.address]
      .into_iter()
      .chain(args.iter().copied())
      .collect()
  }

  pub(crate) fn thread_failure(&self, args: &[&str]) -> String {
    self.failure(&self.thread_args(args))
  }

  pub(crate) fn tree(child: Child, tree: &Path) -> Tree {
    let output = child.wait_with_output().unwrap();

    assert!(
      output.status.success(),
      "{}",
      String::from_utf8(output.stderr).unwrap(),
    );

    Tree::new(serde_json::from_str(&fs::read_to_string(tree).unwrap()).unwrap())
  }

  pub(crate) fn ui(&self, events: &Value, duration: f64) -> Tree {
    let (child, tree) = self.launch(events, duration);
    Self::tree(child, &tree)
  }

  pub(crate) fn until(&self, thread: &str, suffix: &str) -> String {
    let start = Instant::now();

    loop {
      let show = self.thread(&["show", thread]);

      if show.ends_with(suffix) {
        return show;
      }

      assert!(
        start.elapsed() < Duration::from_secs(8),
        "{show}\n{}",
        fs::read_to_string(&self.log).unwrap(),
      );

      std::thread::sleep(Duration::from_millis(10));
    }
  }

  pub(crate) fn worktree(&self, thread: &str) -> PathBuf {
    self.data.join("worktrees").join(thread)
  }
}

impl Drop for Server {
  fn drop(&mut self) {
    self.child.kill().ok();
    self.child.wait().ok();
  }
}

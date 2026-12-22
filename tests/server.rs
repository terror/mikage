use super::*;

pub(crate) struct Server {
  _dir: TempDir,
  _port: File,
  pub(crate) address: String,
  child: Child,
  pub(crate) data: PathBuf,
  log: PathBuf,
  pub(crate) repository: PathBuf,
}

impl Server {
  const PORT: u16 = 20000;

  const PORTS: u16 = 12000;

  #[track_caller]
  pub(crate) fn assert_show(&self, thread: &str, transcript: &str) {
    assert_eq!(
      self.show(thread, transcript.lines().last().unwrap()),
      format!("foo\n{}\n\n{transcript}", self.worktree(thread).display()),
    );
  }

  pub(crate) fn cap(&mut self, blocks: u32) {
    self.child.kill().unwrap();

    self.child.wait().unwrap();

    let mut command = Command::new("sh");

    command
      .args(["-c", "trap '' XFSZ; ulimit -f \"$0\"; exec \"$@\""])
      .arg(blocks.to_string())
      .arg(env!("CARGO_BIN_EXE_mikage"));

    self.child = Self::serve(command, &self.data, &self.log, &self.address);

    self.listen();
  }

  pub(crate) fn cli(&self, group: &str) -> Cli {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mikage"));

    command
      .arg("--data")
      .arg(&self.data)
      .args([group, "--server", &self.address])
      .current_dir(&self.repository);

    Cli::new(command)
  }

  pub(crate) fn exit(&mut self) -> (Option<i32>, String) {
    (
      self.child.wait().unwrap().code(),
      fs::read_to_string(&self.log)
        .unwrap()
        .lines()
        .last()
        .unwrap()
        .to_owned(),
    )
  }

  pub(crate) fn git(repository: &Path, args: &[&str]) {
    assert!(
      Command::new("git")
        .arg("-C")
        .arg(repository)
        .args([
          "-c",
          "user.name=foo",
          "-c",
          "user.email=foo@bar",
          "-c",
          "commit.gpgsign=false",
        ])
        .args(args)
        .status()
        .unwrap()
        .success()
    );
  }

  pub(crate) fn launch(&self, script: &UiScript) -> (Child, PathBuf) {
    let ui =
      Path::new(env!("CARGO_BIN_EXE_mikage")).with_file_name("mikage-desktop");

    assert!(ui.exists(), "build mikage-desktop first with `just e2e`");

    let path = self.log.with_file_name("script.json");

    let tree = self.log.with_file_name("tree.json");

    fs::write(&path, script.to_string()).unwrap();

    let child = Command::new(ui)
      .env("MIKAGE_ADDRESS", &self.address)
      .env("MIKAGE_CONFIG", &self.data)
      .env("MIKAGE_DATA", &self.data)
      .env("SHELL", "/bin/sh")
      .arg("--realtime")
      .arg("--script")
      .arg(&path)
      .args([
        "--duration",
        &script.duration().as_secs_f64().to_string(),
        "--size",
        "1280x720",
      ])
      .arg("--tree")
      .arg(&tree)
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .unwrap();

    (child, tree)
  }

  fn listen(&mut self) {
    self.address = self.poll(|| {
      let log = fs::read_to_string(&self.log).unwrap();

      if log.contains("serving MCP on") {
        Ok(
          log
            .lines()
            .find_map(|line| line.strip_prefix("listening on ws://"))
            .unwrap()
            .to_owned(),
        )
      } else {
        Err(String::new())
      }
    });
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

  pub(crate) fn new() -> Self {
    let dir = TempDir::new().unwrap();

    let root = dir.path().canonicalize().unwrap();

    let data = root.join("data");

    let repository = root.join("repository");

    fs::create_dir(&data).unwrap();

    fs::create_dir(&repository).unwrap();

    fs::create_dir(root.join("bin")).unwrap();

    std::os::unix::fs::symlink(
      Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake-gh.sh"),
      root.join("bin/gh"),
    )
    .unwrap();

    Self::git(&repository, &["init", "-q"]);

    Self::git(&repository, &["commit", "-q", "--allow-empty", "-m", "foo"]);

    fs::write(
      root.join("harnesses.toml"),
      include_str!("../harnesses.toml")
        .parse::<toml::Table>()
        .unwrap()
        .keys()
        .map(|name| {
          format!(
            "[{name}]\nargs = ['{agent}']\nprogram = 'sh'\ntext = {{ args = ['{agent}', 'text'], program = 'sh' }}\n",
            agent = Path::new(env!("CARGO_MANIFEST_DIR"))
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

    let address = format!("127.0.0.1:{port}");

    let mut server = Self {
      _dir: dir,
      _port: reservation,
      child: Self::serve(
        Command::new(env!("CARGO_BIN_EXE_mikage")),
        &data,
        &log,
        &address,
      ),
      address,
      data,
      log,
      repository,
    };

    server.listen();

    server
  }

  pub(crate) fn new_thread(&self, title: &str) -> String {
    self.thread(&["new", title]).trim().to_owned()
  }

  #[track_caller]
  pub(crate) fn poll<T>(&self, mut f: impl FnMut() -> Result<T, String>) -> T {
    let start = Instant::now();

    loop {
      let context = match f() {
        Ok(value) => return value,
        Err(context) => context,
      };

      assert!(
        start.elapsed() < Duration::from_secs(8),
        "{context}\n{}",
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
          && TcpStream::connect(("127.0.0.1", port)).is_err())
        .then_some((port, reservation))
      })
      .expect("no free port to reserve")
  }

  pub(crate) fn restart(&mut self) {
    self.child.kill().unwrap();

    self.child.wait().unwrap();

    self.child = Self::serve(
      Command::new(env!("CARGO_BIN_EXE_mikage")),
      &self.data,
      &self.log,
      &self.address,
    );

    self.listen();
  }

  pub(crate) fn running(pid: &str) -> bool {
    Command::new("kill")
      .args(["-0", pid])
      .stderr(Stdio::null())
      .status()
      .unwrap()
      .success()
  }

  fn serve(
    mut command: Command,
    data: &Path,
    log: &Path,
    address: &str,
  ) -> Child {
    command
      .arg("--data")
      .arg(data)
      .args([
        "serve",
        "--address",
        address,
        "--mcp-address",
        "127.0.0.1:0",
      ])
      .env("MIKAGE_HARNESSES", data.with_file_name("harnesses.toml"))
      .env(
        "PATH",
        format!(
          "{}:{}",
          data.with_file_name("bin").display(),
          std::env::var("PATH").unwrap(),
        ),
      )
      .stdout(Stdio::null())
      .stderr(File::create(log).unwrap())
      .spawn()
      .unwrap()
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

  pub(crate) fn thread(&self, args: &[&str]) -> String {
    self.cli("thread").args(args).success()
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

  pub(crate) fn ui(&self, script: &UiScript) -> Tree {
    let (child, tree) = self.launch(script);
    Self::tree(child, &tree)
  }

  fn until(&self, thread: &str, suffix: &str) -> String {
    self.poll(|| {
      let show = self.thread(&["show", thread]);

      if show.ends_with(suffix) {
        Ok(show)
      } else {
        Err(show)
      }
    })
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

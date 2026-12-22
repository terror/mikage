use super::*;

pub(crate) struct Server {
  _dir: TempDir,
  _port: File,
  pub(crate) address: String,
  pub(crate) data: PathBuf,
  process: Process,
  pub(crate) repository: PathBuf,
  watcher: Watcher,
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

  #[track_caller]
  pub(crate) fn cap(&mut self, blocks: u32) {
    let mut command = Command::new("sh");

    command
      .args(["-c", "trap '' XFSZ; ulimit -f \"$0\"; exec \"$@\""])
      .arg(blocks.to_string())
      .arg(env!("CARGO_BIN_EXE_mikage"));

    self.serve_again(command);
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

  #[track_caller]
  pub(crate) fn exit(&mut self) -> (Option<i32>, String) {
    let (code, _, log) = self.process.end();

    (code, log.lines().last().unwrap().into())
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

  #[track_caller]
  pub(crate) fn launch(&self, script: &UiScript) -> Desktop {
    let ui =
      Path::new(env!("CARGO_BIN_EXE_mikage")).with_file_name("mikage-desktop");

    assert!(ui.exists(), "build mikage-desktop first with `just e2e`");

    let path = self.data.with_file_name("script.json");

    let tree = self.data.with_file_name("tree.json");

    fs::write(&path, script.to_string()).unwrap();

    let mut command = Command::new(ui);

    command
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
      .arg(&tree);

    Desktop::new(Process::new(command, Duration::from_secs(30)), tree)
  }

  #[track_caller]
  pub(crate) fn lists(&self, expected: &str) {
    self.cli("thread").arg("list").stdout(expected).success();
  }

  #[track_caller]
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

    let (port, reservation) = Self::reserve();

    let address = format!("127.0.0.1:{port}");

    let (process, watcher) =
      Self::serve(Command::new(env!("CARGO_BIN_EXE_mikage")), &data, &address);

    Self {
      _dir: dir,
      _port: reservation,
      address,
      data,
      process,
      repository,
      watcher,
    }
  }

  #[track_caller]
  pub(crate) fn new_thread(&self, title: &str) -> String {
    self.thread(&["new", title]).trim().to_owned()
  }

  #[track_caller]
  pub(crate) fn only_thread(&self) -> ThreadId {
    self.until(|state| {
      let mut threads = state.threads().keys();

      threads.next().filter(|_| threads.next().is_none()).copied()
    })
  }

  #[track_caller]
  pub(crate) fn open(&self, title: &str) -> ThreadId {
    self
      .cli("thread")
      .args(["new", title])
      .read()
      .trim()
      .parse()
      .unwrap()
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

  #[track_caller]
  pub(crate) fn restart(&mut self) {
    self.serve_again(Command::new(env!("CARGO_BIN_EXE_mikage")));
  }

  #[track_caller]
  pub(crate) fn send(&self, thread: ThreadId, prompt: &str) -> RunId {
    self
      .cli("thread")
      .arg("send")
      .arg(&thread)
      .arg(prompt)
      .read()
      .trim()
      .parse()
      .unwrap()
  }

  #[track_caller]
  fn serve(
    mut command: Command,
    data: &Path,
    address: &str,
  ) -> (Process, Watcher) {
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
      );

    let process = Process::new(command, Duration::from_secs(5))
      .logs(&format!("listening on ws://{address}"))
      .logs("serving MCP on ");

    (process, Watcher::new(address, data))
  }

  #[track_caller]
  fn serve_again(&mut self, command: Command) {
    self.process.kill();

    (self.process, self.watcher) =
      Self::serve(command, &self.data, &self.address);
  }

  #[track_caller]
  pub(crate) fn settings(&self) -> Value {
    serde_json::from_str(
      &fs::read_to_string(self.data.join("settings.json")).unwrap(),
    )
    .unwrap()
  }

  #[track_caller]
  pub(crate) fn show(&self, thread: &str, last: &str) -> String {
    let start = Instant::now();

    let suffix = format!("{last}\n");

    loop {
      let show = self.thread(&["show", thread]);

      if show.ends_with(&suffix) {
        return show;
      }

      assert!(start.elapsed() < Duration::from_secs(5), "{show}");

      std::thread::sleep(Duration::from_millis(10));
    }
  }

  #[track_caller]
  pub(crate) fn shows(&self, thread: ThreadId, title: &str, transcript: &str) {
    self
      .cli("thread")
      .arg("show")
      .arg(&thread)
      .stdout(format!(
        "{title}\n{}\n\n{transcript}",
        self.worktree(thread).display(),
      ))
      .success();
  }

  #[track_caller]
  pub(crate) fn thread(&self, args: &[&str]) -> String {
    self.cli("thread").args(args).read()
  }

  #[track_caller]
  pub(crate) fn ui(&self, script: &UiScript) -> Tree {
    self.launch(script).finish()
  }

  #[track_caller]
  pub(crate) fn until<T>(&self, f: impl FnMut(&State) -> Option<T>) -> T {
    self
      .watcher
      .until(f)
      .expect("the log never reached the expected state")
  }

  #[track_caller]
  pub(crate) fn wait(&self, run: RunId, expected: &Turn) {
    let mut last = None;

    self.watcher.until(|state| {
      last = Turn::of(state, run);

      last
        .as_ref()
        .filter(|turn| *turn == expected || turn.is_over())
        .map(|_| ())
    });

    assert_eq!(last.as_ref(), Some(expected));
  }

  pub(crate) fn worktree(&self, thread: impl Display) -> PathBuf {
    self.data.join("worktrees").join(thread.to_string())
  }
}

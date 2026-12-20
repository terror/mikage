use super::*;

const AGENT: &str = r#"
reply() {
  printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$1" "$2"
}

pending=

while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) reply "$id" '{"protocolVersion":1}' ;;
    *'"method":"session/new"'*) reply "$id" '{"sessionId":"foo"}' ;;
    *'"method":"session/cancel"'*) reply "$pending" '{"stopReason":"cancelled"}' ;;
    *'"method":"session/prompt"'*'"text":"wait"'*) pending=$id ;;
    *'"method":"session/prompt"'*'"text":"hold"'*)
      printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"foo","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"bar"}}}}\n'
      pending=$id
      ;;
    *'"method":"session/prompt"'*)
      printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"foo","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"bar"}}}}\n'
      reply "$id" '{"stopReason":"end_turn"}'
      ;;
  esac
done
"#;

pub(crate) struct Server {
  _dir: TempDir,
  pub(crate) address: String,
  child: Child,
  data: PathBuf,
  log: PathBuf,
  repository: PathBuf,
}

impl Server {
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

  pub(crate) fn mikage(&self, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_mikage"))
      .arg("--data")
      .arg(&self.data)
      .args(args)
      .current_dir(&self.repository)
      .output()
      .unwrap();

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
      ["claude-code", "codex", "pi"]
        .iter()
        .map(|name| {
          format!("[{name}]\nargs = ['-c', '''{AGENT}''']\nprogram = 'sh'\n")
        })
        .collect::<Vec<String>>()
        .join("\n"),
    )
    .unwrap();

    let log = root.join("log");

    let (address, child) = Self::serve(&data, &log, "127.0.0.1:0");

    Self {
      _dir: dir,
      address,
      child,
      data,
      log,
      repository,
    }
  }

  pub(crate) fn restart(&mut self) {
    self.child.kill().unwrap();

    self.child.wait().unwrap();

    (self.address, self.child) =
      Self::serve(&self.data, &self.log, &self.address);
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

  pub(crate) fn show(&self, thread: &str, state: &str) -> String {
    self.until(thread, &format!("[{state}]\n"))
  }

  pub(crate) fn spawn(&self, args: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_mikage"))
      .arg("--data")
      .arg(&self.data)
      .args(["thread", "--server", &self.address])
      .args(args)
      .stdout(Stdio::piped())
      .spawn()
      .unwrap()
  }

  pub(crate) fn thread(&self, args: &[&str]) -> String {
    self.mikage(
      &["thread", "--server", &self.address]
        .into_iter()
        .chain(args.iter().copied())
        .collect::<Vec<&str>>(),
    )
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

      assert!(start.elapsed() < Duration::from_secs(10), "{show}");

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

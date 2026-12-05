use super::*;

pub struct Client {
  batches: mpsc::UnboundedSender<Batch>,
  markers: AtomicU64,
  seal: Seal,
  stdin: Mutex<ChildStdin>,
}

impl Client {
  const KEYS: usize = 1 << 10;

  pub async fn attach(
    socket: Option<&Path>,
    session: &str,
  ) -> Result<(Self, mpsc::UnboundedReceiver<Result<Update>>)> {
    let mut child = Command::new("tmux")
      .args(
        socket
          .into_iter()
          .flat_map(|socket| [OsStr::new("-S"), socket.as_os_str()]),
      )
      .args(["-C", "attach-session", "-t", session])
      .kill_on_drop(true)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .spawn()
      .context(error::Spawn)?;

    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();

    let (attached_sender, attached_receiver) = oneshot::channel();
    let (batch_sender, batch_receiver) = mpsc::unbounded_channel();
    let (update_sender, update_receiver) = mpsc::unbounded_channel();

    let seal = Seal::new();

    tokio::spawn(
      Reader {
        attached: Some(attached_sender),
        batch: None,
        batches: batch_receiver,
        child,
        parser: Parser::sealed(seal.clone()),
        stdout: BufReader::new(stdout),
        trackers: HashMap::new(),
        updates: update_sender,
      }
      .run(),
    );

    attached_receiver
      .await
      .ok()
      .context(error::Disconnected)??;

    Ok((
      Self {
        batches: batch_sender,
        markers: AtomicU64::new(0),
        seal,
        stdin: Mutex::new(stdin),
      },
      update_receiver,
    ))
  }

  async fn batch<S: AsRef<str>, const N: usize>(
    &self,
    commands: [S; N],
    request: Option<Request>,
  ) -> Result<[Output; N]> {
    for command in &commands {
      let command = command.as_ref();

      ensure!(
        !command.contains(['\0', '\n']),
        error::CommandInvalid { command },
      );
    }

    let line = commands
      .iter()
      .map(AsRef::as_ref)
      .collect::<Vec<&str>>()
      .join(" ; ");

    ensure!(!line.is_empty(), error::CommandInvalid { command: line });

    let seal = format!("display-message -p {}", self.seal);

    let marker = format!(
      "{}-{}",
      self.seal,
      self.markers.fetch_add(1, Ordering::Relaxed),
    );

    let sealed = commands
      .iter()
      .flat_map(|command| [command.as_ref(), &seal])
      .collect::<Vec<&str>>()
      .join(" ; ");

    let lines =
      format!("{sealed}\n{seal} ; display-message -p {marker} ; {seal}\n");

    let (sender, receiver) = oneshot::channel();

    {
      let mut stdin = self.stdin.lock().await;

      self
        .batches
        .send(Batch {
          error: None,
          marker: marker.into_bytes(),
          outputs: Vec::new(),
          request,
          sender,
        })
        .ok()
        .context(error::Disconnected)?;

      stdin
        .write_all(lines.as_bytes())
        .await
        .context(error::Write)?;
    }

    let outputs = receiver.await.ok().context(error::Disconnected)??;

    let count = outputs.len();

    outputs.try_into().ok().context(error::Replies {
      command: line,
      expected: N,
      received: count,
    })
  }

  pub async fn command(&self, command: &str) -> Result<Output> {
    let [output] = self.commands([command]).await?;
    Ok(output)
  }

  pub async fn commands<S: AsRef<str>, const N: usize>(
    &self,
    commands: [S; N],
  ) -> Result<[Output; N]> {
    self.batch(commands, None).await
  }

  pub async fn input(&self, pane: PaneId, data: &[u8]) -> Result {
    for keys in data.chunks(Self::KEYS) {
      let keys = keys
        .iter()
        .map(|key| format!("{key:02x}"))
        .collect::<Vec<String>>()
        .join(" ");

      self
        .command(&format!("send-keys -t {pane} -H {keys}"))
        .await?;
    }

    Ok(())
  }

  pub async fn panes(&self) -> Result {
    self
      .batch(["list-panes -a -F '#{pane_id}'"], Some(Request::Panes))
      .await
      .map(drop)
  }

  pub async fn resize(&self, window: WindowId, size: Option<Size>) -> Result {
    let size = size.map_or_default(|size| size.to_string());

    self
      .command(&format!("refresh-client -C {window}:{size}"))
      .await?;

    Ok(())
  }

  pub async fn snapshot(&self, pane: PaneId) -> Result {
    self
      .batch(Snapshot::commands(pane), Some(Request::Snapshot(pane)))
      .await
      .map(drop)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const OPERATIONS: &[&str] = &[
    "\t",
    "\n",
    "\r",
    "\r\n",
    "\x08",
    "\x1b=",
    "\x1b>",
    "\x1bM",
    "\x1b[0m",
    "\x1b[1K",
    "\x1b[1m",
    "\x1b[2J",
    "\x1b[38;5;{m}m",
    "\x1b[3{n}m",
    "\x1b[4{n}m",
    "\x1b[7m",
    "\x1b[?1000h",
    "\x1b[?1000l",
    "\x1b[?1002h",
    "\x1b[?1002l",
    "\x1b[?1003h",
    "\x1b[?1003l",
    "\x1b[?1005h",
    "\x1b[?1005l",
    "\x1b[?1006h",
    "\x1b[?1006l",
    "\x1b[?1049h",
    "\x1b[?1049l",
    "\x1b[?1h",
    "\x1b[?1l",
    "\x1b[?2004h",
    "\x1b[?2004l",
    "\x1b[?25h",
    "\x1b[?25l",
    "\x1b[?6h",
    "\x1b[?6l",
    "\x1b[J",
    "\x1b[K",
    "\x1b[{m}C",
    "\x1b[{m}D",
    "\x1b[{m}G",
    "\x1b[{m}P",
    "\x1b[{m}X",
    "\x1b[{m}@",
    "\x1b[{n}A",
    "\x1b[{n}B",
    "\x1b[{n}L",
    "\x1b[{n}M",
    "\x1b[{n}S",
    "\x1b[{n}T",
    "\x1b[{n}d",
    "\x1b[{n};{m}H",
    "\x1b[{n};{m}r",
  ];

  const PARTS: &[&str] = &[
    "\t",
    "\r",
    " ",
    "\"",
    "# foo",
    "$FOO",
    "%endif",
    "%hidden FOO=bar",
    "%if 1",
    "'",
    "FOO=bar",
    "\\",
    "display-message -p foo",
    "if-shell true 'display-message -p foo'",
    "kill-session -t bar",
    "run-shell 'echo foo'",
    "{",
    "}",
    "~",
  ];

  const SEPARATORS: &[&str] = &["", " ", " ; ", " \\; ", ";"];

  struct Session {
    client: Client,
    runtime: Runtime,
    updates: mpsc::UnboundedReceiver<Result<Update>>,
  }

  impl Session {
    fn run<F: Future>(runtime: &Runtime, future: F) -> F::Output {
      runtime.block_on(async {
        timeout(Duration::from_secs(5), future).await.unwrap()
      })
    }
  }

  #[hegel::state_machine]
  #[allow(clippy::needless_pass_by_value)]
  impl Session {
    #[rule]
    fn batch(&mut self, tc: TestCase) {
      let foo = tc.draw(token());
      let bar = tc.draw(token());

      assert_eq!(
        Self::run(
          &self.runtime,
          self.client.commands([display(&foo), display(&bar)])
        )
        .unwrap(),
        [[foo.as_bytes()], [bar.as_bytes()]],
      );
    }

    #[rule]
    fn cancelled(&mut self, tc: TestCase) {
      let command = display(&tc.draw(token()));

      Self::run(&self.runtime, async {
        tokio::select! {
          biased;
          _ = self.client.command(&command) => {}
          () = async {} => {}
        }
      });
    }

    #[rule]
    fn command(&mut self, tc: TestCase) {
      let foo = tc.draw(token());

      assert_eq!(
        Self::run(&self.runtime, self.client.command(&display(&foo))).unwrap(),
        [foo.as_bytes()],
      );
    }

    #[rule]
    fn concurrent(&mut self, tc: TestCase) {
      let foo = tc.draw(token());
      let bar = tc.draw(token());
      let baz = tc.draw(token());

      let command = display(&foo);

      let (first, second, third) = Self::run(&self.runtime, async {
        tokio::join!(
          self.client.command(&command),
          self.client.commands([display(&bar), display(&baz)]),
          self.client.command("kill-session -t bar"),
        )
      });

      assert_eq!(first.unwrap(), [foo.as_bytes()]);
      assert_eq!(second.unwrap(), [[bar.as_bytes()], [baz.as_bytes()]]);

      assert_eq!(
        third.unwrap_err().to_string(),
        "tmux command failed: can't find session: bar",
      );
    }

    #[rule]
    fn failure(&mut self, tc: TestCase) {
      let foo = tc.draw(token());
      let index = tc.draw(generators::integers::<usize>().max_value(2));

      let mut commands = [display(&foo), display(&foo), display(&foo)];

      commands[index] = "kill-session -t bar".into();

      assert_eq!(
        Self::run(&self.runtime, self.client.commands(commands))
          .unwrap_err()
          .to_string(),
        "tmux command failed: can't find session: bar",
      );
    }

    #[rule]
    fn invalid(&mut self, tc: TestCase) {
      let before = tc.draw(generators::text());
      let after = tc.draw(generators::text());

      let separator =
        tc.draw(generators::sampled_from(["\0", "\n"].as_slice()));

      let command = format!("{before}{separator}{after}");

      assert_eq!(
        Self::run(&self.runtime, self.client.command(&command))
          .unwrap_err()
          .to_string(),
        format!("invalid command `{}`", command.escape_default()),
      );
    }

    #[rule]
    fn silent(&mut self, tc: TestCase) {
      let command =
        tc.draw(generators::sampled_from(["# foo", "FOO=bar"].as_slice()));

      assert_eq!(
        Self::run(&self.runtime, self.client.command(command))
          .unwrap_err()
          .to_string(),
        format!("expected 1 replies to `{command}` but received 0"),
      );
    }

    #[rule]
    fn snapshot(&mut self, _: TestCase) {
      Self::run(&self.runtime, self.client.snapshot(PaneId(0))).unwrap();

      while !matches!(
        Self::run(&self.runtime, self.updates.recv())
          .unwrap()
          .unwrap(),
        Update::Snapshot(Snapshot {
          pane: PaneId(0),
          ..
        }),
      ) {}
    }

    #[rule]
    fn split(&mut self, tc: TestCase) {
      let foo = tc.draw(token());
      let bar = tc.draw(token());

      let command = format!("{} ; {}", display(&foo), display(&bar));

      assert_eq!(
        Self::run(&self.runtime, self.client.command(&command))
          .unwrap_err()
          .to_string(),
        format!(
          "expected 1 replies to `{}` but received 2",
          command.escape_default(),
        ),
      );
    }

    #[invariant]
    fn synchronized(&mut self, tc: TestCase) {
      let foo = tc.draw(token());

      assert_eq!(
        Self::run(&self.runtime, self.client.command(&display(&foo))).unwrap(),
        [foo.as_bytes()],
      );
    }
  }

  type Cell = (String, bool, bool, vt100::Color, vt100::Color);

  fn cells(terminal: &vt100::Parser) -> Vec<Vec<Cell>> {
    let screen = terminal.screen();

    (0..10)
      .map(|row| {
        (0..40)
          .map(|column| {
            let cell = screen.cell(row, column).unwrap();

            if cell.has_contents() {
              (
                cell.contents().to_string(),
                cell.bold(),
                cell.inverse(),
                cell.fgcolor(),
                cell.bgcolor(),
              )
            } else {
              (
                " ".into(),
                false,
                false,
                vt100::Color::Default,
                cell.bgcolor(),
              )
            }
          })
          .collect()
      })
      .collect()
  }

  async fn consume(
    updates: &mut mpsc::UnboundedReceiver<Result<Update>>,
    terminals: &mut [&mut vt100::Parser],
    count: usize,
  ) {
    let mut consumed = 0;

    while consumed < count {
      if let Update::Notification(Notification::Output { data, .. }) =
        next(updates).await.unwrap()
      {
        for terminal in &mut *terminals {
          terminal.process(&data);
        }

        consumed += data.len();
      }
    }

    assert_eq!(consumed, count);
  }

  fn display(token: &str) -> String {
    format!("display-message -p -- '{token}'")
  }

  async fn next(
    updates: &mut mpsc::UnboundedReceiver<Result<Update>>,
  ) -> Option<Update> {
    timeout(Duration::from_secs(5), updates.recv())
      .await
      .unwrap()
      .transpose()
      .unwrap()
  }

  #[tokio::test]
  async fn alternate_screens_without_a_saved_cursor_are_restored() {
    let server = TestServer::echo();

    let (client, mut updates) = attach(&server).await;

    let data = b"\x1b[?47hbar";

    client.input(PaneId(0), data).await.unwrap();

    consume(&mut updates, &mut [], data.len()).await;

    let terminal = restore(&client, &mut updates).await;

    assert_eq!(terminal.screen().contents().trim_end(), "   bar");
  }

  #[tokio::test]
  async fn attach_error() {
    let server = TestServer::new(&["cat"]);

    assert_eq!(
      Client::attach(Some(&server.socket()), "bar")
        .await
        .err()
        .unwrap()
        .to_string(),
      "tmux command failed: can't find session: bar",
    );
  }

  #[test]
  fn child_is_killed_with_reader() {
    let server = TestServer::new(&["cat"]);

    let runtime = runtime::Builder::new_current_thread()
      .enable_all()
      .build()
      .unwrap();

    let (_client, _updates) = runtime.block_on(attach(&server));

    let clients = || {
      process::Command::new("tmux")
        .arg("-S")
        .arg(server.socket())
        .arg("list-clients")
        .output()
        .unwrap()
        .stdout
    };

    assert_ne!(clients(), b"");

    drop(runtime);

    for _ in 0..500 {
      if clients().is_empty() {
        break;
      }

      thread::sleep(Duration::from_millis(10));
    }

    assert_eq!(clients(), b"");
  }

  #[tokio::test]
  async fn command_errors() {
    let server = TestServer::new(&["cat"]);

    let (client, _) = attach(&server).await;

    for (command, expected) in [
      ("", "invalid command ``"),
      (" ", "tmux command failed: parse error: syntax error"),
      ("# foo", "expected 1 replies to `# foo` but received 0"),
      (
        "%hidden FOO=bar",
        "tmux command failed: parse error: syntax error",
      ),
      ("FOO=bar", "expected 1 replies to `FOO=bar` but received 0"),
      (
        "display-message -p foo ; display-message -p bar",
        "expected 1 replies to `display-message -p foo ; display-message -p \
         bar` but received 2",
      ),
      ("foo\nbar", "invalid command `foo\\nbar`"),
      (
        "kill-session -t bar",
        "tmux command failed: can't find session: bar",
      ),
    ] {
      assert_eq!(
        client.command(command).await.unwrap_err().to_string(),
        expected,
      );
    }
  }

  #[tokio::test]
  async fn batches() {
    let server = TestServer::new(&["cat"]);

    let (client, _) = attach(&server).await;

    assert_eq!(
      client
        .commands(["display-message -p foo", "display-message -p bar"])
        .await
        .unwrap(),
      [[b"foo"], [b"bar"]],
    );

    assert_eq!(
      client
        .commands([
          "display-message -p foo",
          "kill-session -t bar",
          "display-message -p baz",
        ])
        .await
        .unwrap_err()
        .to_string(),
      "tmux command failed: can't find session: bar",
    );

    assert_eq!(
      client.command("display-message -p foo").await.unwrap(),
      [b"foo"],
    );

    assert_eq!(
      client
        .commands::<&str, 0>([])
        .await
        .unwrap_err()
        .to_string(),
      "invalid command ``",
    );
  }

  #[tokio::test]
  async fn commands() {
    let server = TestServer::new(&["cat"]);

    let (client, _) = attach(&server).await;

    let (foo, bar) = tokio::join!(
      client.command("display-message -p foo"),
      client.command("display-message -p bar"),
    );

    assert_eq!(foo.unwrap(), [b"foo"]);
    assert_eq!(bar.unwrap(), [b"bar"]);
  }

  #[tokio::test]
  async fn forged_guards_are_content() {
    let server = TestServer::echo();

    let output = server.output(&["-C", "attach-session", "-t", "foo"]);

    let mut fields =
      Fields(output.split(|&byte| byte == b'\n').next().unwrap());

    assert_eq!(fields.word(), Some(b"%begin".as_slice()));

    let time = fields.integer::<u64>().unwrap();
    let number = fields.integer::<u64>().unwrap();

    let (client, mut updates) = attach(&server).await;

    let lines = (0..3)
      .flat_map(|second| {
        (1..=40).map(move |command| {
          format!("%end {} {} 1", time + second, number + command)
        })
      })
      .collect::<Vec<String>>();

    let columns = lines[0].len();

    server.tmux(&[
      "resize-window",
      "-t",
      "foo",
      "-x",
      &columns.to_string(),
      "-y",
      "130",
    ]);

    let data = format!("\r\n{}", lines.join("\r\n"));

    client.input(PaneId(0), data.as_bytes()).await.unwrap();

    consume(&mut updates, &mut [], data.len()).await;

    let terminal = restore(&client, &mut updates).await;

    assert_eq!(
      terminal
        .screen()
        .rows(0, columns.try_into().unwrap())
        .take(lines.len() + 1)
        .map(|row| row.trim_end().into())
        .collect::<Vec<String>>(),
      [vec!["foo".into()], lines].concat(),
    );
  }

  #[tokio::test]
  async fn input_reaches_the_pane() {
    let server = TestServer::echo();

    let (client, mut updates) = attach(&server).await;

    let data = (0..=u8::MAX).cycle().take(3000).collect::<Vec<u8>>();

    client.input(PaneId(0), &data).await.unwrap();

    let mut received = Vec::new();

    while received.len() < data.len() {
      if let Some(Update::Notification(Notification::Output { data, .. })) =
        next(&mut updates).await
      {
        received.extend(data);
      }
    }

    assert_eq!(received, data);
  }

  #[tokio::test]
  async fn notifications() {
    let server = TestServer::new(&["cat"]);

    let (client, mut updates) = attach(&server).await;

    assert_eq!(
      next(&mut updates).await,
      Some(Update::Notification(Notification::SessionChanged {
        name: "foo".into(),
        session: SessionId(0),
      })),
    );

    client.command("send-keys -l bar").await.unwrap();

    assert_eq!(
      next(&mut updates).await,
      Some(Update::Notification(Notification::Output {
        data: b"bar".into(),
        pane: PaneId(0),
      })),
    );

    server.tmux(&["kill-server"]);

    while next(&mut updates).await.is_some() {}

    assert_eq!(
      client
        .command("display-message -p foo")
        .await
        .unwrap_err()
        .to_string(),
      "tmux control mode client disconnected",
    );
  }

  #[tokio::test]
  async fn resizing() {
    async fn case(
      client: &Client,
      updates: &mut mpsc::UnboundedReceiver<Result<Update>>,
      size: Option<Size>,
      expected: &str,
    ) {
      client.resize(WindowId(0), size).await.unwrap();

      let layout = loop {
        if let Some(Update::Notification(Notification::LayoutChange {
          layout,
          ..
        })) = next(updates).await
        {
          break layout;
        }
      };

      assert_eq!(
        layout.parse::<Layout>().unwrap(),
        Layout([(PaneId(0), expected.parse().unwrap())].into()),
      );
    }

    let server = TestServer::new(&["cat"]);

    let (client, mut updates) = attach(&server).await;

    let size = Size {
      columns: 20,
      rows: 5,
    };

    case(&client, &mut updates, Some(size), "20x5").await;
    case(&client, &mut updates, None, "80x24").await;
  }

  #[tokio::test]
  async fn snapshots() {
    let server = TestServer::new(&[
      "sh",
      "-c",
      indoc! {r#"
        while read -r id; do
          i=0
          while [ "$i" -lt 2000 ]; do
            i=$((i + 1))
            printf '\033[3'
            printf '%dm' "$((i % 8))"
            printf '%08d' "$i"
          done
          printf '\033[0m[%s]' "$id"
        done
      "#},
    ]);

    let (client, mut updates) = attach(&server).await;

    let pane = PaneId(0);

    for id in 0..20 {
      client
        .commands([format!("send-keys -l {id}"), "send-keys Enter".into()])
        .await
        .unwrap();

      sleep(Duration::from_micros(id % 10 * 300)).await;

      client.snapshot(pane).await.unwrap();

      let snapshot = loop {
        if let Update::Snapshot(snapshot) = next(&mut updates).await.unwrap() {
          break snapshot;
        }
      };

      let mut terminal = vt100::Parser::new(
        NonZeroU16::new(snapshot.size.rows).unwrap(),
        NonZeroU16::new(snapshot.size.columns).unwrap(),
        0,
      );

      terminal.process(&snapshot.data);

      while !terminal.screen().contents().contains(&format!("[{id}]")) {
        if let Update::Notification(Notification::Output { data, .. }) =
          next(&mut updates).await.unwrap()
        {
          terminal.process(&data);
        }
      }

      let [screen, cursor] = client
        .commands([
          format!("capture-pane -p -t {pane}"),
          format!("display-message -p -t {pane} '#{{cursor_y}} #{{cursor_x}}'"),
        ])
        .await
        .unwrap();

      assert_eq!(
        terminal
          .screen()
          .rows(0, snapshot.size.columns)
          .map(|row| row.trim_end().to_string())
          .collect::<Vec<String>>(),
        screen
          .iter()
          .map(|row| str::from_utf8(row).unwrap().trim_end().to_string())
          .collect::<Vec<String>>(),
      );

      let (row, column) = terminal.screen().cursor_position();

      assert_eq!(format!("{row} {column}").as_bytes(), cursor.concat());
    }
  }

  #[tokio::test]
  #[hegel::test(profile = "tmux")]
  async fn lines_keep_replies_matched(tc: TestCase) {
    let parts = tc.draw(
      generators::vecs(generators::sampled_from(PARTS))
        .min_size(1)
        .max_size(4),
    );

    let separators = tc.draw(
      generators::vecs(generators::sampled_from(SEPARATORS))
        .min_size(parts.len())
        .max_size(parts.len()),
    );

    let line = parts
      .iter()
      .zip(separators)
      .flat_map(|(part, separator)| [*part, separator])
      .collect::<String>();

    let server = TestServer::new(&["cat"]);

    let (client, _updates) = attach(&server).await;

    timeout(Duration::from_secs(5), client.command(&line))
      .await
      .unwrap()
      .ok();

    assert_eq!(
      timeout(
        Duration::from_secs(5),
        client.command("display-message -p bar")
      )
      .await
      .unwrap()
      .unwrap(),
      [b"bar"],
    );
  }

  fn program(tc: &TestCase) -> Vec<String> {
    let count =
      tc.draw_silent(generators::integers::<u8>().min_value(1).max_value(20));

    (0..count)
      .map(|_| {
        if tc.draw_silent(generators::booleans()) {
          return tc.draw_silent(
            generators::text()
              .alphabet("abcXYZ019 !#%&*+-./:;<=>?@[]^_{|}~éλ")
              .min_size(1)
              .max_size(50),
          );
        }

        let n = tc.draw_silent(generators::integers::<u8>().max_value(12));
        let m = tc.draw_silent(generators::integers::<u8>().max_value(45));

        tc.draw_silent(generators::sampled_from(OPERATIONS))
          .replace("{n}", &n.to_string())
          .replace("{m}", &m.to_string())
      })
      .collect()
  }

  #[tokio::test]
  async fn panes_are_listed() {
    let server = TestServer::new(&["cat"]);

    let (client, mut updates) = attach(&server).await;

    for panes in [[PaneId(0)].as_slice(), &[PaneId(0), PaneId(1)]] {
      client.panes().await.unwrap();

      let listed = loop {
        if let Update::Panes(panes) = next(&mut updates).await.unwrap() {
          break panes;
        }
      };

      assert_eq!(listed, panes.iter().copied().collect::<BTreeSet<PaneId>>());

      server.tmux(&["split-window", "-t", "%0", "cat"]);
    }
  }

  #[hegel::test(profile = "tmux")]
  fn replies_reach_their_callers(tc: TestCase) {
    let runtime = runtime::Builder::new_current_thread()
      .enable_all()
      .build()
      .unwrap();

    let server = TestServer::new(&["cat"]);

    let (client, updates) = runtime.block_on(attach(&server));

    hegel::stateful::machine(Session {
      client,
      runtime,
      updates,
    })
    .run(tc);
  }

  async fn restore(
    client: &Client,
    updates: &mut mpsc::UnboundedReceiver<Result<Update>>,
  ) -> vt100::Parser {
    client.snapshot(PaneId(0)).await.unwrap();

    let snapshot = loop {
      if let Update::Snapshot(snapshot) = next(updates).await.unwrap() {
        break snapshot;
      }
    };

    let mut terminal = vt100::Parser::new(
      NonZeroU16::new(snapshot.size.rows).unwrap(),
      NonZeroU16::new(snapshot.size.columns).unwrap(),
      0,
    );

    terminal.process(&snapshot.data);

    terminal
  }

  #[tokio::test]
  async fn saved_cursors_outlive_the_alternate_screen() {
    let server = TestServer::echo();

    let (client, mut updates) = attach(&server).await;

    let data = b"\x1b[1m\x1b[?1049h\x1b[?1049l\x1b[m\n";

    client.input(PaneId(0), data).await.unwrap();

    consume(&mut updates, &mut [], data.len()).await;

    let mut terminal = restore(&client, &mut updates).await;

    terminal.process(b"\x1b[?1049lbar");

    let screen = terminal.screen();

    assert_eq!(
      (
        screen.contents().trim_end().into(),
        screen.cursor_position(),
        screen.attributes_formatted(),
      ),
      (String::from("foobar"), (0, 6), "\x1b[m\x1b[1m".into()),
    );
  }

  #[tokio::test]
  #[hegel::test(profile = "tmux")]
  async fn snapshots_resume_the_stream(tc: TestCase) {
    let program = program(&tc).concat();

    let split =
      tc.draw(generators::integers::<usize>().max_value(program.len()));

    let (before, after) = program.as_bytes().split_at(split);

    tc.note(&format!(
      "{:?} {:?}",
      before.escape_ascii().to_string(),
      after.escape_ascii().to_string(),
    ));

    let server = TestServer::new(&[
      "sh",
      "-c",
      "stty raw -echo && printf foo && exec cat",
    ]);

    let (client, mut updates) = attach(&server).await;

    timeout(Duration::from_secs(5), async {
      while client
        .command("display-message -p -t %0 '#{cursor_x}'")
        .await
        .unwrap()
        != [b"3"]
      {
        sleep(Duration::from_millis(5)).await;
      }
    })
    .await
    .unwrap();

    let mut reference = restore(&client, &mut updates).await;

    client.input(PaneId(0), before).await.unwrap();

    consume(&mut updates, &mut [&mut reference], before.len()).await;

    let mut restored = restore(&client, &mut updates).await;

    client.input(PaneId(0), after).await.unwrap();

    consume(
      &mut updates,
      &mut [&mut reference, &mut restored],
      after.len(),
    )
    .await;

    let [screen, expected] = client
      .commands([
        "capture-pane -e -N -p -t %0",
        "display-message -p -t %0 '#{cursor_y} #{cursor_x} \
         #{?alternate_on,1,0} #{?keypad_cursor_flag,1,0} \
         #{?keypad_flag,1,0} #{?bracket_paste_flag,1,0} #{?cursor_flag,1,0} \
         #{?mouse_standard_flag,1,0} #{?mouse_button_flag,1,0} \
         #{?mouse_all_flag,1,0} #{?mouse_utf8_flag,1,0} \
         #{?mouse_sgr_flag,1,0}'",
      ])
      .await
      .unwrap();

    let mut actual = vt100::Parser::new(
      NonZeroU16::new(10).unwrap(),
      NonZeroU16::new(40).unwrap(),
      0,
    );

    for (row, line) in screen.iter().enumerate() {
      actual.process(format!("\x1b[{};1H", row + 1).as_bytes());
      actual.process(line);
    }

    tc.assume(
      cells(&reference) == cells(&actual)
        && [state(&reference).into_bytes()] == expected.as_slice(),
    );

    assert_eq!(
      (cells(&restored), state(&restored)),
      (cells(&reference), state(&reference)),
    );
  }

  fn state(terminal: &vt100::Parser) -> String {
    let screen = terminal.screen();

    let (row, column) = screen.cursor_position();

    let mouse = match screen.mouse_protocol_mode() {
      vt100::MouseProtocolMode::None => "0 0 0",
      vt100::MouseProtocolMode::ButtonMotion => "0 1 0",
      vt100::MouseProtocolMode::AnyMotion => "0 0 1",
      _ => "1 0 0",
    };

    let encoding = match screen.mouse_protocol_encoding() {
      vt100::MouseProtocolEncoding::Default => "0 0",
      vt100::MouseProtocolEncoding::Utf8 => "1 0",
      vt100::MouseProtocolEncoding::Sgr => "0 1",
    };

    format!(
      "{row} {column} {} {} {} {} {} {mouse} {encoding}",
      u8::from(screen.alternate_screen()),
      u8::from(screen.application_cursor()),
      u8::from(screen.application_keypad()),
      u8::from(screen.bracketed_paste()),
      u8::from(!screen.hide_cursor()),
    )
  }

  fn token() -> impl hegel::generators::PrintableGenerator<String> {
    generators::text()
      .alphabet("abcxyzABCXYZ019 _-.,:/+=@~^&*()[]{}<>|!?;\\\"")
      .min_size(1)
  }
}

use super::*;

pub struct Client {
  batches: mpsc::UnboundedSender<Batch>,
  markers: AtomicU64,
  stdin: Mutex<ChildStdin>,
}

impl Client {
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

    tokio::spawn(
      Reader {
        attached: Some(attached_sender),
        batch: None,
        batches: batch_receiver,
        child,
        parser: Parser::default(),
        stdout: BufReader::new(stdout),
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
        stdin: Mutex::new(stdin),
      },
      update_receiver,
    ))
  }

  async fn batch<S: AsRef<str>, const N: usize>(
    &self,
    commands: [S; N],
    snapshot: Option<PaneId>,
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

    let marker =
      format!("mikage-{}", self.markers.fetch_add(1, Ordering::Relaxed));

    let (sender, receiver) = oneshot::channel();

    {
      let mut stdin = self.stdin.lock().await;

      self
        .batches
        .send(Batch {
          error: None,
          marker: marker.clone().into_bytes(),
          outputs: Vec::new(),
          sender,
          snapshot,
        })
        .ok()
        .context(error::Disconnected)?;

      stdin
        .write_all(format!("{line}\ndisplay-message -p {marker}\n").as_bytes())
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

  pub async fn snapshot(&self, pane: PaneId) -> Result {
    self
      .batch(Snapshot::commands(pane), Some(pane))
      .await
      .map(drop)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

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
        timeout(Duration::from_secs(10), future).await.unwrap()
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
      let command = tc.draw(generators::sampled_from(
        [" ", "# foo", "%hidden FOO=bar", "FOO=bar"].as_slice(),
      ));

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

  fn display(token: &str) -> String {
    format!("display-message -p -- '{token}'")
  }

  async fn next(
    updates: &mut mpsc::UnboundedReceiver<Result<Update>>,
  ) -> Option<Update> {
    timeout(Duration::from_secs(10), updates.recv())
      .await
      .unwrap()
      .transpose()
      .unwrap()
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

    let (_client, _updates) = runtime
      .block_on(Client::attach(Some(&server.socket()), "foo"))
      .unwrap();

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

    let (client, _) =
      Client::attach(Some(&server.socket()), "foo").await.unwrap();

    for (command, expected) in [
      ("", "invalid command ``"),
      (" ", "expected 1 replies to ` ` but received 0"),
      ("# foo", "expected 1 replies to `# foo` but received 0"),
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

    let (client, _) =
      Client::attach(Some(&server.socket()), "foo").await.unwrap();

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

    let (client, _) =
      Client::attach(Some(&server.socket()), "foo").await.unwrap();

    let (foo, bar) = tokio::join!(
      client.command("display-message -p foo"),
      client.command("display-message -p bar"),
    );

    assert_eq!(foo.unwrap(), [b"foo"]);
    assert_eq!(bar.unwrap(), [b"bar"]);
  }

  #[tokio::test]
  async fn notifications() {
    let server = TestServer::new(&["cat"]);

    let (client, mut updates) =
      Client::attach(Some(&server.socket()), "foo").await.unwrap();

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

    let (client, mut updates) =
      Client::attach(Some(&server.socket()), "foo").await.unwrap();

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
        NonZeroU16::new(snapshot.rows).unwrap(),
        NonZeroU16::new(snapshot.columns).unwrap(),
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
          .rows(0, snapshot.columns)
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

    let (client, _updates) =
      Client::attach(Some(&server.socket()), "foo").await.unwrap();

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

  #[hegel::test(profile = "tmux")]
  fn replies_reach_their_callers(tc: TestCase) {
    let runtime = runtime::Builder::new_current_thread()
      .enable_all()
      .build()
      .unwrap();

    let server = TestServer::new(&["cat"]);

    let (client, updates) = runtime
      .block_on(Client::attach(Some(&server.socket()), "foo"))
      .unwrap();

    hegel::stateful::machine(Session {
      client,
      runtime,
      updates,
    })
    .run(tc);
  }

  fn token() -> impl hegel::generators::PrintableGenerator<String> {
    generators::text()
      .alphabet("abcxyzABCXYZ019 _-.,:/+=@~^&*()[]{}<>|!?;\\\"")
      .min_size(1)
  }
}

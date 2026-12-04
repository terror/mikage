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

      ensure!(!command.contains('\n'), error::CommandInvalid { command });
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
}

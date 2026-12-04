use super::*;

pub struct Client {
  replies: mpsc::UnboundedSender<oneshot::Sender<Reply>>,
  stdin: Mutex<ChildStdin>,
}

impl Client {
  pub async fn attach(
    socket: Option<&Path>,
    session: &str,
  ) -> Result<(Self, mpsc::UnboundedReceiver<Result<Notification>>)> {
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
    let (notification_sender, notification_receiver) =
      mpsc::unbounded_channel();
    let (reply_sender, reply_receiver) = mpsc::unbounded_channel();

    tokio::spawn(
      Reader {
        attached: Some(attached_sender),
        child,
        notifications: notification_sender,
        parser: Parser::default(),
        replies: reply_receiver,
        stdout: BufReader::new(stdout),
      }
      .run(),
    );

    attached_receiver
      .await
      .ok()
      .context(error::Disconnected)??;

    Ok((
      Self {
        replies: reply_sender,
        stdin: Mutex::new(stdin),
      },
      notification_receiver,
    ))
  }

  pub async fn command(&self, command: &str) -> Reply {
    ensure!(
      !command.trim().is_empty()
        && !command.trim_start().starts_with('#')
        && !command.contains('\n'),
      error::CommandInvalid { command },
    );

    let (sender, receiver) = oneshot::channel();

    {
      let mut stdin = self.stdin.lock().await;

      self
        .replies
        .send(sender)
        .ok()
        .context(error::Disconnected)?;

      stdin
        .write_all(format!("{command}\n").as_bytes())
        .await
        .context(error::Write)?;
    }

    receiver.await.ok().context(error::Disconnected)?
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  async fn next(
    notifications: &mut mpsc::UnboundedReceiver<Result<Notification>>,
  ) -> Option<Notification> {
    timeout(Duration::from_secs(10), notifications.recv())
      .await
      .unwrap()
      .transpose()
      .unwrap()
  }

  #[tokio::test]
  async fn attach_error() {
    let server = TestServer::new();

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
    let server = TestServer::new();

    let (client, _) =
      Client::attach(Some(&server.socket()), "foo").await.unwrap();

    for (command, expected) in [
      ("", "invalid command ``"),
      ("# foo", "invalid command `# foo`"),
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
  async fn commands() {
    let server = TestServer::new();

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
    let server = TestServer::new();

    let (client, mut notifications) =
      Client::attach(Some(&server.socket()), "foo").await.unwrap();

    assert_eq!(
      next(&mut notifications).await,
      Some(Notification::SessionChanged {
        name: "foo".into(),
        session: SessionId(0),
      }),
    );

    client.command("send-keys -l bar").await.unwrap();

    assert_eq!(
      next(&mut notifications).await,
      Some(Notification::Output {
        data: b"bar".into(),
        pane: PaneId(0),
      }),
    );

    server.tmux(&["kill-server"]);

    assert_eq!(
      next(&mut notifications).await,
      Some(Notification::Exit { reason: None }),
    );

    assert_eq!(next(&mut notifications).await, None);

    assert_eq!(
      client
        .command("display-message -p foo")
        .await
        .unwrap_err()
        .to_string(),
      "tmux control mode client disconnected",
    );
  }
}

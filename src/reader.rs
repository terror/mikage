use super::*;

pub(crate) struct Reader {
  pub(crate) attached: Option<oneshot::Sender<Reply>>,
  pub(crate) child: Child,
  pub(crate) notifications: mpsc::UnboundedSender<Result<Notification>>,
  pub(crate) parser: Parser,
  pub(crate) replies: mpsc::UnboundedReceiver<oneshot::Sender<Reply>>,
  pub(crate) stdout: BufReader<ChildStdout>,
}

impl Reader {
  fn block(&mut self, block: Block) {
    let sender = if block.flags & 1 == 1 {
      self.replies.try_recv().ok()
    } else {
      self.attached.take()
    };

    if let Some(sender) = sender {
      sender.send(Self::reply(block)).ok();
    }
  }

  async fn read(&mut self) -> Result {
    let mut line = Vec::new();

    loop {
      line.clear();

      if self
        .stdout
        .read_until(b'\n', &mut line)
        .await
        .context(error::Read)?
        == 0
      {
        return Ok(());
      }

      if line.last() == Some(&b'\n') {
        line.pop();
      }

      match self.parser.parse(&line)? {
        Some(Event::Block(block)) => self.block(block),
        Some(Event::Notification(notification)) => {
          self.notifications.send(Ok(notification)).ok();
        }
        None => {}
      }
    }
  }

  fn reply(block: Block) -> Reply {
    if block.success {
      return Ok(block.output);
    }

    let message =
      String::from_utf8(block.output.join(&b'\n')).map_err(|error| {
        error::Parse {
          line: error.into_bytes(),
        }
        .build()
      })?;

    error::Command { message }.fail()
  }

  pub(crate) async fn run(mut self) {
    if let Err(error) = self.read().await {
      self.notifications.send(Err(error)).ok();
    }

    self.child.kill().await.ok();
  }
}

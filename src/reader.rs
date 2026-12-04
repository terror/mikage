use super::*;

pub(crate) struct Reader {
  pub(crate) attached: Option<oneshot::Sender<Result>>,
  pub(crate) batch: Option<Batch>,
  pub(crate) batches: mpsc::UnboundedReceiver<Batch>,
  pub(crate) child: Child,
  pub(crate) notifications: mpsc::UnboundedSender<Result<Notification>>,
  pub(crate) parser: Parser,
  pub(crate) stdout: BufReader<ChildStdout>,
}

impl Reader {
  fn block(&mut self, block: Block) {
    let client = block.flags & 1 == 1;

    let output = Self::output(block);

    if !client {
      if let Some(sender) = self.attached.take() {
        sender.send(output.map(drop)).ok();
      }

      return;
    }

    let Some(mut batch) =
      self.batch.take().or_else(|| self.batches.try_recv().ok())
    else {
      return;
    };

    match output {
      Ok(output) => {
        batch.outputs.push(output);

        if batch.outputs.len() < batch.count {
          self.batch = Some(batch);
        } else {
          batch.sender.send(Ok(batch.outputs)).ok();
        }
      }
      Err(error) => {
        batch.sender.send(Err(error)).ok();
      }
    }
  }

  fn output(block: Block) -> Result<Output> {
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

  pub(crate) async fn run(mut self) {
    if let Err(error) = self.read().await {
      self.notifications.send(Err(error)).ok();
    }

    self.child.kill().await.ok();
  }
}

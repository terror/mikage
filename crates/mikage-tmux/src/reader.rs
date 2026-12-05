use super::*;

pub(crate) struct Reader {
  pub(crate) attached: Option<oneshot::Sender<Result>>,
  pub(crate) batch: Option<Batch>,
  pub(crate) batches: mpsc::UnboundedReceiver<Batch>,
  pub(crate) child: Child,
  pub(crate) parser: Parser,
  pub(crate) stdout: BufReader<ChildStdout>,
  pub(crate) trackers: HashMap<PaneId, Tracker>,
  pub(crate) updates: mpsc::UnboundedSender<Result<Update>>,
}

impl Reader {
  fn block(&mut self, block: Block) {
    let control = block.control();

    let output = Self::output(block);

    if !control {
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
      Ok(output) if output == [batch.marker.as_slice()] => {
        let reply = batch.error.map_or(Ok(batch.outputs), Err);
        batch.sender.send(reply).ok();
        return;
      }
      Ok(output) => {
        batch.outputs.push(output);

        if let Err(error) = self.publish(&batch) {
          batch.error.get_or_insert(error);
        }
      }
      Err(error) => {
        batch.error.get_or_insert(error);
      }
    }

    self.batch = Some(batch);
  }

  fn notification(&mut self, notification: Notification) {
    if let Notification::ExtendedOutput { data, pane, .. }
    | Notification::Output { data, pane } = &notification
    {
      self.trackers.entry(*pane).or_default().feed(data);
    }

    self
      .updates
      .send(Ok(Update::Notification(notification)))
      .ok();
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

  fn panes(lines: &[Vec<u8>]) -> Result<BTreeSet<PaneId>> {
    lines
      .iter()
      .map(|line| str::from_utf8(line).ok()?.parse().ok())
      .collect::<Option<BTreeSet<PaneId>>>()
      .context(error::Parse {
        line: lines.join(&b'\n'),
      })
  }

  fn publish(&mut self, batch: &Batch) -> Result {
    let update = match (batch.request, batch.outputs.as_slice()) {
      (Some(Request::Panes), [panes]) => Update::Panes(Self::panes(panes)?),
      (
        Some(Request::Snapshot(pane)),
        [_, visible, saved, state, pending, _],
      ) => {
        Update::Snapshot(self.snapshot(pane, visible, saved, state, pending)?)
      }
      _ => return Ok(()),
    };

    self.updates.send(Ok(update)).ok();

    Ok(())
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

      for event in self.parser.parse(&line)? {
        match event {
          Event::Block(block) => self.block(block),
          Event::Notification(notification) => self.notification(notification),
        }
      }
    }
  }

  pub(crate) async fn run(mut self) {
    if let Err(error) = self.read().await {
      self.updates.send(Err(error)).ok();
    }

    self.child.kill().await.ok();
  }

  fn snapshot(
    &mut self,
    pane: PaneId,
    visible: &[Vec<u8>],
    saved: &[Vec<u8>],
    state: &[Vec<u8>],
    pending: &[Vec<u8>],
  ) -> Result<Snapshot> {
    let state = state.concat();

    let tracker = self.trackers.entry(pane).or_default();

    Snapshot::new(pane, visible, saved, &state, &pending.concat(), tracker)
      .context(error::Parse { line: state })
  }
}

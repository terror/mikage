use super::*;

pub(crate) struct Connection<'a> {
  pub(crate) cursors: Mutex<BTreeMap<PaneId, Cursor>>,
  pub(crate) daemon: &'a Daemon,
  pub(crate) id: u64,
  pub(crate) wake: Notify,
}

impl Connection<'_> {
  pub(crate) async fn close(&self) {
    self
      .daemon
      .commands
      .send(Command::Disconnect {
        connection: self.id,
      })
      .await
      .ok();
  }

  async fn collect(&self) -> Result<Vec<ServerMessage>> {
    let mut state = self.daemon.state.lock().await;

    ensure!(!state.closed, error::Stopped);

    let mut messages = Vec::new();

    self.cursors.lock().await.retain(|&id, cursor| {
      match state.pane(id).advance(id, cursor) {
        Step::Idle => {}
        Step::Message(message) => {
          let closed = matches!(message, ServerMessage::Closed { .. });
          messages.push(message);
          return !closed;
        }
        Step::Request => {
          self.daemon.snapshots.send(id).ok();
        }
      }

      true
    });

    Ok(messages)
  }

  pub(crate) async fn read<R: AsyncRead + Unpin>(
    &self,
    mut reader: FrameReader<R>,
  ) -> Result {
    while let Some(message) = reader.receive().await? {
      let command = match message {
        ClientMessage::Claim { size, window } => Command::Claim {
          connection: self.id,
          size: Some(size),
          window,
        },
        ClientMessage::Input { data, pane } => Command::Input { data, pane },
        ClientMessage::Release { window } => Command::Claim {
          connection: self.id,
          size: None,
          window,
        },
        ClientMessage::Unwatch { pane } => {
          self.cursors.lock().await.remove(&pane);
          continue;
        }
        ClientMessage::Watch { have, pane } => {
          let mut state = self.daemon.state.lock().await;

          let cursor =
            have.map_or_else(|| state.pane(pane).wait(), Cursor::Streaming);

          self.cursors.lock().await.insert(pane, cursor);

          self.wake.notify_one();

          continue;
        }
      };

      self
        .daemon
        .commands
        .send(command)
        .await
        .ok()
        .context(error::Stopped)?;
    }

    Ok(())
  }

  pub(crate) async fn write<W: AsyncWrite + Unpin>(
    &self,
    mut writer: FrameWriter<W>,
  ) -> Result {
    let mut changes = self.daemon.changes.subscribe();

    loop {
      let messages = self.collect().await?;

      for message in &messages {
        writer.send(message).await?;
      }

      if messages.is_empty() {
        tokio::select! {
          result = changes.changed() => {
            result.ok().context(error::Stopped)?;
          }
          () = self.wake.notified() => {}
        }
      }
    }
  }
}

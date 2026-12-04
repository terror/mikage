use super::*;

pub(crate) struct Connection<'a> {
  pub(crate) cursors: Mutex<BTreeMap<PaneId, Cursor>>,
  pub(crate) daemon: &'a Daemon,
  pub(crate) wake: Notify,
}

impl Connection<'_> {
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
      match message {
        ClientMessage::Input { data, pane } => {
          self
            .daemon
            .inputs
            .send((pane, data))
            .await
            .ok()
            .context(error::Stopped)?;
        }
        ClientMessage::Unwatch { pane } => {
          self.cursors.lock().await.remove(&pane);
        }
        ClientMessage::Watch { have, pane } => {
          let mut state = self.daemon.state.lock().await;

          let cursor =
            have.map_or_else(|| state.pane(pane).wait(), Cursor::Streaming);

          self.cursors.lock().await.insert(pane, cursor);

          self.wake.notify_one();
        }
      }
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

use super::*;

pub(crate) struct Connection<'a> {
  pub(crate) cursors: Mutex<BTreeMap<PaneId, Cursor>>,
  pub(crate) daemon: &'a Daemon,
  pub(crate) id: u64,
  pub(crate) wake: Notify,
}

impl Connection<'_> {
  async fn claim(&self, window: WindowId, size: Option<Size>) {
    let mut state = self.daemon.state.lock().await;

    let size = state.claim(self.id, window, size);

    self
      .daemon
      .requests
      .send(Request::Resize { size, window })
      .ok();
  }

  pub(crate) async fn close(&self) {
    let mut state = self.daemon.state.lock().await;

    for (window, size) in state.disconnect(self.id) {
      self
        .daemon
        .requests
        .send(Request::Resize { size, window })
        .ok();
    }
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
          self
            .daemon
            .requests
            .send(Request::Snapshot { pane: id })
            .ok();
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
        ClientMessage::Claim { size, window } => {
          self.claim(window, Some(size)).await;
        }
        ClientMessage::Input { data, pane } => {
          self
            .daemon
            .inputs
            .send((pane, data))
            .await
            .ok()
            .context(error::Stopped)?;
        }
        ClientMessage::Release { window } => self.claim(window, None).await,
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

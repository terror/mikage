use super::*;

pub(crate) struct Commander<'a> {
  pub(crate) claims: Claims,
  pub(crate) client: &'a Client,
  pub(crate) daemon: &'a Daemon,
}

impl Commander<'_> {
  async fn execute(&mut self, command: Command) -> Result {
    match command {
      Command::Claim(claim) => {
        self.claims.claim(claim);
        self.resize(claim.window).await?;
      }
      Command::Disconnect { connection } => {
        for window in self.claims.disconnect(connection) {
          self.resize(window).await?;
        }
      }
      Command::Input { data, pane } => {
        self.client.input(pane, &data).await.accepted()?;
      }
      Command::Release { connection, window } => {
        self.claims.release(connection, window);
        self.resize(window).await?;
      }
    }

    Ok(())
  }

  async fn resize(&self, window: WindowId) -> Result {
    self
      .client
      .resize(window, self.claims.size(window))
      .await
      .accepted()?;

    Ok(())
  }

  pub(crate) async fn run(
    mut self,
    mut commands: mpsc::Receiver<Command>,
    mut snapshots: mpsc::UnboundedReceiver<PaneId>,
  ) -> Result {
    loop {
      tokio::select! {
        Some(command) = commands.recv() => self.execute(command).await?,
        Some(pane) = snapshots.recv() => self.snapshot(pane).await?,
        () = self.daemon.reap.notified() => self.client.panes().await?,
      }
    }
  }

  async fn snapshot(&self, pane: PaneId) -> Result {
    if self.client.snapshot(pane).await.accepted()?.is_none() {
      self.daemon.state.lock().await.panes.remove(&pane);
      self.daemon.changes.send_replace(());
    }

    Ok(())
  }
}

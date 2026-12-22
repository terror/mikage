use super::*;

pub(crate) struct Held {
  pub(crate) gate: Arc<tokio::sync::Mutex<()>>,
  pub(crate) running: Box<dyn Running>,
}

impl Running for Held {
  fn kill(&mut self) -> BoxFuture<'_, io::Result<()>> {
    Box::pin(async {
      drop(self.gate.lock().await);
      self.running.kill().await
    })
  }

  fn wait(&mut self) -> BoxFuture<'_, io::Result<ExitStatus>> {
    self.running.wait()
  }
}

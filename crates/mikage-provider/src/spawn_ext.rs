use super::*;

static SPAWN: RwLock<()> = RwLock::new(());

pub trait SpawnExt {
  fn output_shared(
    &mut self,
  ) -> impl Future<Output = io::Result<Output>> + Send;

  fn spawn_exclusive(&mut self) -> io::Result<tokio::process::Child>;
}

impl SpawnExt for tokio::process::Command {
  async fn output_shared(&mut self) -> io::Result<Output> {
    let child = {
      let _guard = SPAWN.read().unwrap_or_else(PoisonError::into_inner);

      self
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?
    };

    child.wait_with_output().await
  }

  fn spawn_exclusive(&mut self) -> io::Result<tokio::process::Child> {
    let _guard = SPAWN.write().unwrap_or_else(PoisonError::into_inner);

    self.spawn()
  }
}

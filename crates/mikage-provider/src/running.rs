use super::*;

pub(crate) trait Running: Send {
  fn kill(&mut self) -> BoxFuture<'_, io::Result<()>>;

  fn wait(&mut self) -> BoxFuture<'_, io::Result<ExitStatus>>;
}

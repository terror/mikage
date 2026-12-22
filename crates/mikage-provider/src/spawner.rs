use super::*;

type Spawn = dyn Fn(&mut Command, Stderr) -> io::Result<Process> + Send + Sync;

#[derive(Clone)]
pub struct Spawner(Arc<Spawn>);

impl Spawner {
  pub fn new(
    spawn: impl Fn(&mut Command, Stderr) -> io::Result<Process>
    + Send
    + Sync
    + 'static,
  ) -> Self {
    Self(Arc::new(spawn))
  }

  pub fn spawn(
    &self,
    command: &mut Command,
    stderr: Stderr,
  ) -> io::Result<Process> {
    (self.0)(command, stderr)
  }
}

impl Default for Spawner {
  fn default() -> Self {
    Self::new(Process::spawn)
  }
}

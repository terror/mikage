use super::*;

static SPAWN: RwLock<()> = RwLock::new(());

pub trait SpawnExt {
  fn output_shared(
    &mut self,
  ) -> impl Future<Output = io::Result<Output>> + Send;

  fn spawn_exclusive(&mut self) -> io::Result<Child>;
}

impl SpawnExt for Command {
  async fn output_shared(&mut self) -> io::Result<Output> {
    let (mut stdout, mut stderr) =
      (tempfile::tempfile()?, tempfile::tempfile()?);

    let mut child = {
      let _guard = SPAWN.read().unwrap_or_else(PoisonError::into_inner);

      self
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?
    };

    let status = child.wait().await?;

    let read = |file: &mut File| {
      let mut bytes = Vec::new();
      file.rewind()?;
      file.read_to_end(&mut bytes)?;
      io::Result::Ok(bytes)
    };

    Ok(Output {
      status,
      stdout: read(&mut stdout)?,
      stderr: read(&mut stderr)?,
    })
  }

  fn spawn_exclusive(&mut self) -> io::Result<Child> {
    let _guard = SPAWN.write().unwrap_or_else(PoisonError::into_inner);

    self.spawn()
  }
}

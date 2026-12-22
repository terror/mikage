use super::*;

pub struct Process {
  child: Child,
  group: ProcessGroup,
}

impl Process {
  pub async fn kill(&mut self) -> io::Result<()> {
    let group = self.group.kill().await;

    self.child.kill().await?;

    group
  }

  pub async fn output(self, input: &[u8]) -> io::Result<Output> {
    let Self { mut child, group } = self;

    let mut stdin = child.stdin.take().unwrap();

    let (_, output) = tokio::join!(
      async move { stdin.write_all(input).await },
      child.wait_with_output(),
    );

    drop(group);

    output
  }

  pub fn pipes(&mut self) -> (ChildStdin, ChildStdout) {
    (
      self.child.stdin.take().unwrap(),
      self.child.stdout.take().unwrap(),
    )
  }

  pub fn spawn(
    command: &mut Command,
    stderr: impl Into<Stdio>,
  ) -> io::Result<Self> {
    let group = ProcessGroup::new()?;

    let child = command
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(stderr)
      .process_group(group.id())
      .kill_on_drop(true)
      .spawn_exclusive()?;

    Ok(Self { child, group })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::os::unix::process::ExitStatusExt};

  fn sleep() -> Process {
    Process::spawn(Command::new("sleep").arg("60"), Stdio::null()).unwrap()
  }

  #[tokio::test]
  async fn group() {
    let Process { mut child, group } = sleep();

    drop(group);

    assert_eq!(child.wait().await.unwrap().signal(), Some(9));
  }

  #[tokio::test]
  async fn kill() {
    let mut process = sleep();

    process.kill().await.unwrap();

    assert_eq!(process.child.try_wait().unwrap().unwrap().signal(), Some(9),);
  }
}

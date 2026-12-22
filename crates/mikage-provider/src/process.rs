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
  use {
    super::*,
    std::os::unix::process::ExitStatusExt,
    tokio::io::{AsyncBufReadExt, BufReader},
  };

  fn sleep() -> Process {
    Process::spawn(Command::new("sleep").arg("60"), Stdio::null()).unwrap()
  }

  #[tokio::test]
  async fn group() {
    let Process { mut child, group } = sleep();

    drop(group);

    assert_eq!(child.wait().await.unwrap().signal(), Some(15));
  }

  #[tokio::test]
  async fn kill() {
    async fn case(script: &str) -> (Option<i32>, Option<i32>) {
      let mut process =
        Process::spawn(Command::new("sh").args(["-c", script]), Stdio::null())
          .unwrap();

      let (_stdin, stdout) = process.pipes();

      BufReader::new(stdout)
        .read_line(&mut String::new())
        .await
        .unwrap();

      process.kill().await.unwrap();

      let status = process.child.try_wait().unwrap().unwrap();

      (status.code(), status.signal())
    }

    assert_eq!(
      case("trap 'cat < /dev/null; exit 3' TERM; echo; sleep 60 & wait").await,
      (Some(3), None),
    );

    assert_eq!(case("trap '' TERM; echo; cat").await, (None, Some(9)));
  }
}

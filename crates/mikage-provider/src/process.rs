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
    let Self {
      mut child,
      mut group,
    } = self;

    let mut stdin = child.stdin.take().unwrap();

    let stdout = Self::read(child.stdout.take());

    let stderr = Self::read(child.stderr.take());

    let exit = async {
      let status = child.wait().await;
      group.kill().await.ok();
      status
    };

    let (_, status, stdout, stderr) = tokio::join!(
      async move { stdin.write_all(input).await },
      exit,
      stdout,
      stderr,
    );

    Ok(Output {
      status: status?,
      stdout: stdout?,
      stderr: stderr?,
    })
  }

  pub fn pipes(&mut self) -> (ChildStdin, ChildStdout) {
    (
      self.child.stdin.take().unwrap(),
      self.child.stdout.take().unwrap(),
    )
  }

  async fn read(pipe: Option<impl AsyncRead + Unpin>) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();

    if let Some(mut pipe) = pipe {
      pipe.read_to_end(&mut bytes).await?;
    }

    Ok(bytes)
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
      case("trap 'exit 3' TERM; echo; while :; do :; done").await,
      (Some(3), None),
    );

    assert_eq!(case("trap '' TERM; echo; cat").await, (None, Some(9)));
  }
}

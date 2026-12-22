use super::*;

pub(crate) struct ChildProcess {
  pub(crate) child: Child,
  group: ProcessGroup,
}

impl ChildProcess {
  pub(crate) fn spawn(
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

impl Running for ChildProcess {
  fn kill(&mut self) -> BoxFuture<'_, io::Result<()>> {
    Box::pin(async {
      let group = self.group.kill().await;

      self.child.kill().await?;

      group
    })
  }

  fn wait(&mut self) -> BoxFuture<'_, io::Result<ExitStatus>> {
    Box::pin(async {
      let status = self.child.wait().await;
      self.group.kill().await.ok();
      status
    })
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    std::os::unix::process::ExitStatusExt,
    tokio::io::{AsyncBufReadExt, BufReader},
  };

  #[tokio::test]
  async fn group() {
    let ChildProcess { mut child, group } =
      ChildProcess::spawn(Command::new("sleep").arg("60"), Stdio::null())
        .unwrap();

    drop(group);

    assert_eq!(child.wait().await.unwrap().signal(), Some(15));
  }

  #[tokio::test]
  async fn kill() {
    async fn case(script: &str) -> (Option<i32>, Option<i32>) {
      let mut process = ChildProcess::spawn(
        Command::new("sh").args(["-c", script]),
        Stdio::null(),
      )
      .unwrap();

      let _stdin = process.child.stdin.take();

      BufReader::new(process.child.stdout.take().unwrap())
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

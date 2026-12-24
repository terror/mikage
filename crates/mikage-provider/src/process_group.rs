use super::*;

pub(crate) struct ProcessGroup {
  anchor: Child,
}

impl ProcessGroup {
  pub(crate) fn id(&self) -> i32 {
    i32::try_from(self.anchor.id().unwrap()).unwrap()
  }

  pub(crate) async fn kill(&mut self) -> io::Result<()> {
    self.anchor.wait().await?;
    Ok(())
  }

  pub(crate) fn new() -> io::Result<Self> {
    Ok(Self {
      anchor: Command::new("/bin/sh")
        .args(["-c", include_str!("process_group.sh")])
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn_exclusive()?,
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::os::unix::process::ExitStatusExt};

  #[tokio::test]
  async fn drop() {
    let group = ProcessGroup::new().unwrap();

    let mut member = Command::new("sleep")
      .arg("60")
      .process_group(group.id())
      .spawn()
      .unwrap();

    std::mem::drop(group);

    assert_eq!(member.wait().await.unwrap().signal(), Some(15));
  }

  #[tokio::test]
  async fn kill() {
    let mut group = ProcessGroup::new().unwrap();

    let mut member = Command::new("cat")
      .process_group(group.id())
      .stdin(Stdio::piped())
      .stdout(Stdio::null())
      .spawn()
      .unwrap();

    group.kill().await.unwrap();

    assert_eq!(member.wait().await.unwrap().signal(), Some(15));
  }
}

use super::*;

pub struct ProcessGroup {
  anchor: Child,
}

impl ProcessGroup {
  #[must_use]
  pub fn id(&self) -> i32 {
    i32::try_from(self.anchor.id()).unwrap()
  }

  pub fn new() -> io::Result<Self> {
    Ok(Self {
      anchor: Command::new("sh")
        .args(["-c", "read -r line; kill -s KILL 0"])
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?,
    })
  }
}

impl Drop for ProcessGroup {
  fn drop(&mut self) {
    drop(self.anchor.stdin.take());
    self.anchor.wait().ok();
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::os::unix::process::ExitStatusExt};

  #[test]
  fn drop() {
    let group = ProcessGroup::new().unwrap();

    let mut member = Command::new("sleep")
      .arg("60")
      .process_group(group.id())
      .spawn()
      .unwrap();

    std::mem::drop(group);

    assert_eq!(member.wait().unwrap().signal(), Some(9));
  }
}

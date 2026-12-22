use super::*;

pub(crate) struct Gate(std::fs::File);

impl Gate {
  #[track_caller]
  pub(crate) fn new(path: &Utf8Path) -> Self {
    let status = process::Command::new("mkfifo").arg(path).status().unwrap();

    assert!(status.success());

    let file = std::fs::File::options()
      .read(true)
      .write(true)
      .open(path)
      .unwrap();

    Self(file)
  }

  #[track_caller]
  pub(crate) fn open(&mut self) {
    std::io::Write::write_all(&mut self.0, b"\n").unwrap();
  }
}

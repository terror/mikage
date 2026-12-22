use super::*;

pub enum Stderr {
  File(File),
  Null,
  Piped,
}

impl From<Stderr> for Stdio {
  fn from(stderr: Stderr) -> Self {
    match stderr {
      Stderr::File(file) => file.into(),
      Stderr::Null => Self::null(),
      Stderr::Piped => Self::piped(),
    }
  }
}

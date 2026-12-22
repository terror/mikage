use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Request {
  Command(Command),
  Create(NewThread),
  Scratch { select: bool },
}

impl Request {
  pub(crate) fn name(&self) -> String {
    match self {
      Self::Command(command) => {
        json!(command)["type"].as_str().unwrap_or_default().into()
      }
      Self::Create(_) => "create".into(),
      Self::Scratch { .. } => "scratch".into(),
    }
  }
}

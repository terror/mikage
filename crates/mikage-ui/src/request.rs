use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Request {
  Command(Command),
  Create(NewThread),
  Visit { command: Command, from: Selection },
}

impl Request {
  pub(crate) fn name(&self) -> String {
    match self {
      Self::Command(command) | Self::Visit { command, .. } => {
        json!(command)["type"].as_str().unwrap_or_default().into()
      }
      Self::Create(_) => "create".into(),
    }
  }
}

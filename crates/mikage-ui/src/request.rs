use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Request {
  Command(Command),
  Create {
    base: Option<String>,
    config: BTreeMap<String, String>,
    harness: HarnessName,
    project: ProjectId,
    prompt: Prompt,
  },
  Scratch {
    select: bool,
  },
}

impl Request {
  pub(crate) fn name(&self) -> String {
    match self {
      Self::Command(command) => {
        json!(command)["type"].as_str().unwrap_or_default().into()
      }
      Self::Create { .. } => "create".into(),
      Self::Scratch { .. } => "scratch".into(),
    }
  }
}

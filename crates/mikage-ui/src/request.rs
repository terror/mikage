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

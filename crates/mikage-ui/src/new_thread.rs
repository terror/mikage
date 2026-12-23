use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NewThread {
  pub(crate) config: BTreeMap<String, String>,
  pub(crate) draft: DraftKey,
  pub(crate) harness: HarnessName,
  pub(crate) placement: Placement,
  pub(crate) project: ProjectId,
  pub(crate) prompt: Prompt,
}

use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NewThread {
  pub(crate) base: Option<String>,
  pub(crate) config: BTreeMap<String, String>,
  pub(crate) draft: DraftKey,
  pub(crate) harness: HarnessName,
  pub(crate) project: ProjectId,
  pub(crate) prompt: Prompt,
}

use super::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum DraftKey {
  Answer(ApprovalId),
  Automation,
  Hero,
  Queued(RunId),
  Thread(ThreadId),
}

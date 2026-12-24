use super::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum DraftKey {
  Answer(ApprovalId),
  Automation,
  Hero,
  Queued(RunId),
  Thread(ThreadId),
}

impl DraftKey {
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  pub(crate) fn created(self, thread: ThreadId) -> Self {
    match self {
      Self::Answer(_) | Self::Hero | Self::Queued(_) | Self::Thread(_) => {
        Self::Thread(thread)
      }
      Self::Automation => self,
    }
  }
}

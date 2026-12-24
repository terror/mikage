use super::*;

impl ResponseKind {
  #[must_use]
  pub fn kept(self) -> bool {
    match self {
      Self::AutomationCreated
      | Self::AutomationOpened
      | Self::AutomationTriggered
      | Self::Delegated
      | Self::Done
      | Self::RunQueued
      | Self::ThreadCreated => true,
      Self::Branches
      | Self::CleanupStarted
      | Self::CloneStarted
      | Self::Diff
      | Self::File
      | Self::Files
      | Self::Harnesses
      | Self::Machine
      | Self::ProjectOpened => false,
    }
  }
}

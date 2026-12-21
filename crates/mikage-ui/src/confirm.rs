use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Confirm {
  CloseTerminal(u32),
  DeleteThread(ThreadId),
  Provider {
    action: ProviderAction,
    harness: HarnessName,
  },
  RemoveProject(ProjectId),
}

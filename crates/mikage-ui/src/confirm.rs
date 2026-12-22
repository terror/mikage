use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Confirm {
  CloseTerminal {
    id: u32,
    thread: ThreadId,
  },
  DeleteThread(ThreadId),
  Provider {
    action: ProviderAction,
    harness: HarnessName,
  },
  RemoveProject(ProjectId),
}

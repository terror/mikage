use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Confirm {
  CloseTerminal {
    id: u32,
    thread: ThreadId,
  },
  Commit {
    branch: String,
    publish: Publish,
    thread: ThreadId,
  },
  DeleteThread(ThreadId),
  DeleteThreads(Vec<ThreadId>),
  McpServer(McpName),
  Provider {
    action: ProviderAction,
    harness: HarnessName,
  },
  Push {
    branch: String,
    thread: ThreadId,
  },
  RemoveProject(ProjectId),
}

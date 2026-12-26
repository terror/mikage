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
  #[cfg_attr(target_arch = "wasm32", expect(dead_code))]
  Quit,
  RemoveProject(ProjectId),
  Restart,
}

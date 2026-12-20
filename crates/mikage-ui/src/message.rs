use super::*;

pub(crate) enum Message {
  Branches(ProjectId, Vec<String>, Option<String>),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  CancelFailed(RunId),
  Connected(Arc<dyn Remote>),
  Diff(ThreadId, DiffOptions, Result<Vec<FileDiff>, String>),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Disconnected,
  Error(String),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Failed(String),
  Files((ProjectId, Option<ThreadId>), Vec<String>),
  Harnesses(Vec<HarnessInfo>),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Mismatch(Skew),
  Notification(Notification),
  Select(Selection),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Starting,
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Unsent {
    error: String,
    prompt: Prompt,
    thread: Option<ThreadId>,
  },
}

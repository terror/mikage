use super::*;

pub(crate) enum Message {
  Connected(Arc<dyn Remote>),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Disconnected,
  Error(String),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Failed(String),
  Harnesses(Vec<HarnessInfo>),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Mismatch(Skew),
  Notification(Notification),
  Reply {
    command: Command,
    result: Result<Response, String>,
  },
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

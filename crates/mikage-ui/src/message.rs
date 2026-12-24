use super::*;

pub(crate) enum Message {
  Connected(Arc<dyn Remote>),
  Created {
    draft: DraftKey,
    thread: ThreadId,
  },
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Disconnected,
  Error(String),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Failed(String),
  Harnesses(Vec<HarnessInfo>),
  Latest(Option<Version>),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Mismatch(Skew),
  Notification(Notification),
  Permission {
    mode: NotificationMode,
    permission: rune_notify::Permission,
  },
  Reply {
    command: Command,
    result: Result<Response, String>,
  },
  Select(Selection),
  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  Starting,
  Unsent {
    draft: DraftKey,
    error: String,
    prompt: Prompt,
  },
  Visited {
    command: Command,
    from: Selection,
    result: Result<Response, String>,
  },
}

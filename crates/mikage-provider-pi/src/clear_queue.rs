use super::*;

#[derive(Serialize)]
pub(crate) struct ClearQueue;

impl PiCommand for ClearQueue {
  const NAME: &'static str = "clear_queue";

  type Response = IgnoredAny;
}

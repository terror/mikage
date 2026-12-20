use super::*;

#[derive(Serialize)]
pub(crate) struct Abort;

impl PiCommand for Abort {
  const NAME: &'static str = "abort";

  type Response = IgnoredAny;
}

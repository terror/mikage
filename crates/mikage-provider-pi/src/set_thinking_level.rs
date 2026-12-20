use super::*;

#[derive(Serialize)]
pub(crate) struct SetThinkingLevel {
  pub(crate) level: String,
}

impl PiCommand for SetThinkingLevel {
  const NAME: &'static str = "set_thinking_level";

  type Response = IgnoredAny;
}

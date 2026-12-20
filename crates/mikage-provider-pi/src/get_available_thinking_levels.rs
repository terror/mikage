use super::*;

#[derive(Serialize)]
pub(crate) struct GetAvailableThinkingLevels;

impl PiCommand for GetAvailableThinkingLevels {
  const NAME: &'static str = "get_available_thinking_levels";

  type Response = ThinkingLevels;
}

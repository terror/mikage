use super::*;

#[derive(Serialize)]
pub(crate) struct GetLastAssistantText;

impl PiCommand for GetLastAssistantText {
  const NAME: &'static str = "get_last_assistant_text";

  type Response = LastAssistantText;
}

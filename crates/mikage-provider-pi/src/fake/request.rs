use super::*;

#[derive(Deserialize)]
#[serde(
  rename_all = "snake_case",
  rename_all_fields = "camelCase",
  tag = "type"
)]
pub(crate) enum Request {
  Abort,
  ClearQueue,
  ExtensionUiResponse {
    #[serde(default)]
    confirmed: bool,
  },
  GetAvailableModels,
  GetAvailableThinkingLevels,
  GetCommands,
  GetLastAssistantText,
  GetState,
  Prompt {
    message: String,
  },
  SetModel {
    model_id: String,
  },
  Steer {
    message: String,
  },
}

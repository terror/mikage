use super::*;

#[derive(Serialize)]
pub(crate) struct ExtensionUiResponse {
  #[serde(flatten)]
  pub(crate) answer: DialogAnswer,
  pub(crate) id: String,
}

impl ExtensionUiResponse {
  pub(crate) fn allowed(id: String) -> Self {
    Self {
      answer: DialogAnswer::Confirmed { confirmed: true },
      id,
    }
  }

  pub(crate) fn declined(id: String) -> Self {
    Self {
      answer: DialogAnswer::Cancelled { cancelled: true },
      id,
    }
  }
}

impl PiCommand for ExtensionUiResponse {
  const NAME: &'static str = "extension_ui_response";

  type Response = IgnoredAny;
}

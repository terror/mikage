use super::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Message {
  #[serde(rename = "errorMessage")]
  pub(crate) error: Option<&'static str>,
  pub(crate) model: Option<String>,
  pub(crate) role: &'static str,
  pub(crate) stop_reason: &'static str,
  pub(crate) usage: Option<TokenUsage>,
}

impl Message {
  pub(crate) fn error() -> Self {
    Self {
      error: Some("bar"),
      ..Self::new("error")
    }
  }

  pub(crate) fn new(stop_reason: &'static str) -> Self {
    Self {
      error: None,
      model: None,
      role: "assistant",
      stop_reason,
      usage: None,
    }
  }
}

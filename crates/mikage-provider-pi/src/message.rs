use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Message {
  #[serde(rename = "errorMessage")]
  pub(crate) error: Option<String>,
  pub(crate) role: Role,
  pub(crate) stop_reason: Option<PiStopReason>,
}

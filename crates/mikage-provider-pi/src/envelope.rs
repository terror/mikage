use super::*;

#[derive(Serialize)]
pub(crate) struct Envelope<C> {
  #[serde(flatten)]
  pub(crate) command: C,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub(crate) id: Option<String>,
  #[serde(rename = "type")]
  pub(crate) kind: &'static str,
}

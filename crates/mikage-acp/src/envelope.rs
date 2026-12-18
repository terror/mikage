use super::*;

#[derive(Deserialize)]
pub(crate) struct Envelope {
  pub(crate) error: Option<v1::Error>,
  pub(crate) id: Option<RequestId>,
  pub(crate) method: Option<String>,
  #[serde(default)]
  pub(crate) params: Value,
  pub(crate) result: Option<Value>,
}

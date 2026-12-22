use super::*;

#[derive(Deserialize)]
pub(crate) struct Envelope {
  #[serde(default)]
  pub(crate) id: String,
  #[serde(flatten)]
  pub(crate) request: Request,
}

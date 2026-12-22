use super::*;

#[derive(Serialize)]
pub(crate) struct Entry {
  #[serde(skip_serializing_if = "Option::is_none")]
  pub(crate) description: Option<&'static str>,
  pub(crate) name: &'static str,
  pub(crate) source: &'static str,
}

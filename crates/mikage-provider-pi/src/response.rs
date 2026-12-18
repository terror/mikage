use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct Response {
  pub(crate) data: Option<Value>,
  pub(crate) error: Option<String>,
  pub(crate) id: Option<String>,
  pub(crate) success: bool,
}

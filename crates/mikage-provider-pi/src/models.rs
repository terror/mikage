use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct Models {
  pub(crate) models: Vec<Model>,
}

use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct Model {
  pub(crate) id: String,
  pub(crate) name: String,
  pub(crate) provider: String,
}

impl Model {
  pub(crate) fn value(&self) -> String {
    format!("{}/{}", self.provider, self.id)
  }
}

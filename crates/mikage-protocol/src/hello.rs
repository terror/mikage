use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Hello {
  pub build: String,
  pub pid: u32,
  pub version: String,
}

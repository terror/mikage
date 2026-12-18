use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Mcp {
  pub bridge: Utf8PathBuf,
  pub instructions: String,
  pub token: String,
  pub url: String,
}

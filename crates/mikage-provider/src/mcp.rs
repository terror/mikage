use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Mcp {
  pub bridge: Utf8PathBuf,
  pub token: String,
  pub url: String,
}

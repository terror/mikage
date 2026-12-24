use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Mcp {
  pub bridge: Utf8PathBuf,
  pub instructions: String,
  pub token: String,
  pub url: String,
}

impl Mcp {
  pub const BRIDGE: &'static str = "mcp-bridge";

  pub const TOKEN: &'static str = "MIKAGE_MCP_TOKEN";

  pub const URL: &'static str = "MIKAGE_MCP_URL";
}

use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct McpServerInfo {
  pub enabled: bool,
  pub name: McpName,
  pub transport: McpTransport,
}

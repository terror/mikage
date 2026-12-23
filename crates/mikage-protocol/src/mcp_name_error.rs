use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum McpNameError {
  #[snafu(display("invalid MCP server name `{name}`"))]
  Invalid { name: String },
  #[snafu(display("MCP server name `{name}` is reserved"))]
  Reserved { name: String },
}

use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct OpenSession {
  pub cwd: Utf8PathBuf,
  pub harness: Harness,
  pub history: Option<String>,
  pub log: Utf8PathBuf,
  pub mcp: Option<Mcp>,
  pub resume: Option<Resume>,
  pub servers: Vec<McpServer>,
}

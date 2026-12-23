use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum McpServer {
  Http {
    headers: BTreeMap<String, String>,
    name: McpName,
    url: String,
  },
  Stdio {
    args: Vec<String>,
    command: String,
    env: BTreeMap<String, String>,
    name: McpName,
  },
}

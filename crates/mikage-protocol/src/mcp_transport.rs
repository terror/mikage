use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum McpTransport {
  Command {
    args: Vec<String>,
    command: String,
    env: BTreeMap<String, String>,
    secrets: BTreeSet<String>,
  },
  Url {
    headers: BTreeSet<String>,
    url: String,
  },
}

impl McpTransport {
  #[must_use]
  pub fn address(&self) -> String {
    match self {
      Self::Command { args, command, .. } => std::iter::once(command)
        .chain(args)
        .map(String::as_str)
        .collect::<Vec<&str>>()
        .join(" "),
      Self::Url { url, .. } => url.clone(),
    }
  }
}

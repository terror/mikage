use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Mcp {
  pub bridge: Utf8PathBuf,
  pub instructions: String,
  pub token: String,
  pub url: String,
}

impl Mcp {
  pub const INSTRUCTIONS: &'static str = "MIKAGE_INSTRUCTIONS";

  pub const TOKEN: &'static str = "MIKAGE_MCP_TOKEN";

  pub const URL: &'static str = "MIKAGE_MCP_URL";

  #[must_use]
  pub fn env(&self) -> BTreeMap<String, String> {
    [
      (Self::INSTRUCTIONS, &self.instructions),
      (Self::TOKEN, &self.token),
      (Self::URL, &self.url),
    ]
    .into_iter()
    .map(|(name, value)| (name.into(), value.clone()))
    .collect()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn env() {
    assert_eq!(
      Mcp {
        bridge: "/foo".into(),
        instructions: "bar".into(),
        token: "baz".into(),
        url: "qux".into(),
      }
      .env(),
      [
        ("MIKAGE_INSTRUCTIONS".into(), "bar".into()),
        ("MIKAGE_MCP_TOKEN".into(), "baz".into()),
        ("MIKAGE_MCP_URL".into(), "qux".into()),
      ]
      .into(),
    );
  }
}

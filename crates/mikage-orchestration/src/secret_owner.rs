use super::*;

#[derive(
  Clone,
  Debug,
  DeserializeFromStr,
  Eq,
  Ord,
  PartialEq,
  PartialOrd,
  SerializeDisplay,
)]
pub(crate) enum SecretOwner {
  Harness(HarnessName),
  McpEnv(McpName),
  McpHeader(McpName),
}

impl SecretOwner {
  const ENV: &str = ".env";

  const HEADER: &str = ".header";

  const MCP: &str = "mcp.";

  pub(crate) fn of(key: &SettingKey) -> Option<(Self, &str)> {
    match key {
      SettingKey::McpHeader { header, server } => {
        Some((Self::McpHeader(server.clone()), header))
      }
      SettingKey::McpSecret { server, variable } => {
        Some((Self::McpEnv(server.clone()), variable))
      }
      SettingKey::Secret { harness, variable } => {
        Some((Self::Harness(harness.clone()), variable))
      }
      _ => None,
    }
  }
}

impl Display for SecretOwner {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Harness(harness) => write!(f, "{harness}"),
      Self::McpEnv(server) => write!(f, "{}{server}{}", Self::MCP, Self::ENV),
      Self::McpHeader(server) => {
        write!(f, "{}{server}{}", Self::MCP, Self::HEADER)
      }
    }
  }
}

impl FromStr for SecretOwner {
  type Err = Error;

  fn from_str(s: &str) -> Result<Self> {
    let Some(server) = s.strip_prefix(Self::MCP) else {
      return s
        .parse()
        .ok()
        .map(Self::Harness)
        .context(error::SecretOwner { owner: s });
    };

    let owner = if let Some(server) = server.strip_suffix(Self::ENV) {
      server.parse().ok().map(Self::McpEnv)
    } else {
      server
        .strip_suffix(Self::HEADER)
        .and_then(|server| server.parse().ok())
        .map(Self::McpHeader)
    };

    owner.context(error::SecretOwner { owner: s })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Option<SecretOwner>) {
      assert_eq!(s.parse::<SecretOwner>().ok(), expected);

      if let Some(expected) = expected {
        assert_eq!(expected.to_string(), s);
      }
    }

    case("foo", Some(SecretOwner::Harness("foo".parse().unwrap())));
    case(
      "mcp.foo.env",
      Some(SecretOwner::McpEnv("foo".parse().unwrap())),
    );
    case(
      "mcp.foo.header",
      Some(SecretOwner::McpHeader("foo".parse().unwrap())),
    );
    case("mcp.foo", None);
    case("mcp.Foo.env", None);
    case("Foo", None);

    assert_eq!(
      "Foo".parse::<SecretOwner>().unwrap_err().to_string(),
      "invalid secret owner `Foo`",
    );
  }
}

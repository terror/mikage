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
pub struct McpName(String);

impl McpName {
  const LENGTH: usize = 48;

  pub const RESERVED: &str = "mikage";
}

impl Display for McpName {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl FromStr for McpName {
  type Err = McpNameError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    ensure! {
      s.len() <= Self::LENGTH
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.chars().all(|c| {
          c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_')
        }),
      mcp_name_error::Invalid { name: s },
    }

    ensure! {
      s != Self::RESERVED,
      mcp_name_error::Reserved { name: s },
    }

    Ok(Self(s.into()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Result<(), &str>) {
      assert_eq!(
        s.parse::<McpName>().map_err(|error| error.to_string()),
        match expected {
          Ok(()) => Ok(McpName(s.into())),
          Err(message) => Err(message.into()),
        },
      );
    }

    case("foo", Ok(()));
    case("foo-bar_0", Ok(()));
    case(&"a".repeat(48), Ok(()));
    case(
      &"a".repeat(49),
      Err(&format!("invalid MCP server name `{}`", "a".repeat(49))),
    );
    case("", Err("invalid MCP server name ``"));
    case("0foo", Err("invalid MCP server name `0foo`"));
    case("Foo", Err("invalid MCP server name `Foo`"));
    case("foo.bar", Err("invalid MCP server name `foo.bar`"));
    case("mikage", Err("MCP server name `mikage` is reserved"));
  }
}

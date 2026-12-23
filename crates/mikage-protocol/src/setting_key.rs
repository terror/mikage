use super::*;

#[derive(
  Clone,
  Debug,
  DeserializeFromStr,
  EnumDiscriminants,
  Eq,
  Ord,
  PartialEq,
  PartialOrd,
  SerializeDisplay,
)]
#[strum_discriminants(name(SettingKind), derive(EnumIter))]
pub enum SettingKey {
  Args {
    harness: HarnessName,
  },
  Base {
    harness: HarnessName,
  },
  BranchPrefix,
  Cleanup,
  DeleteInactive,
  DeleteLogs,
  DeleteMerged,
  DeleteUnchanged,
  Enabled {
    harness: HarnessName,
  },
  Env {
    harness: HarnessName,
    variable: String,
  },
  Favorites {
    harness: HarnessName,
  },
  Harness,
  Hidden {
    harness: HarnessName,
  },
  Keep,
  KeepAwake,
  Label {
    harness: HarnessName,
  },
  McpArgs {
    server: McpName,
  },
  McpCommand {
    server: McpName,
  },
  McpEnabled {
    server: McpName,
  },
  McpEnv {
    server: McpName,
    variable: String,
  },
  McpHeader {
    header: String,
    server: McpName,
  },
  McpSecret {
    server: McpName,
    variable: String,
  },
  McpUrl {
    server: McpName,
  },
  Option {
    harness: HarnessName,
    option: String,
  },
  Program {
    harness: HarnessName,
  },
  Reprobe,
  Secret {
    harness: HarnessName,
    variable: String,
  },
  SettleInactive,
  StartFromRemote,
  Suggestions,
  Summaries,
  TextHarness,
  TextModel {
    harness: HarnessName,
  },
  Titles,
}

impl SettingKey {
  const VARIABLE: usize = 128;

  #[must_use]
  pub fn definition(&self) -> &'static Definition {
    SettingKind::from(self).definition()
  }

  #[must_use]
  pub fn harness(&self) -> Option<&HarnessName> {
    match self {
      Self::Args { harness }
      | Self::Base { harness }
      | Self::Enabled { harness }
      | Self::Env { harness, .. }
      | Self::Favorites { harness }
      | Self::Hidden { harness }
      | Self::Label { harness }
      | Self::Option { harness, .. }
      | Self::Program { harness }
      | Self::Secret { harness, .. }
      | Self::TextModel { harness } => Some(harness),
      Self::BranchPrefix
      | Self::Cleanup
      | Self::DeleteInactive
      | Self::DeleteLogs
      | Self::DeleteMerged
      | Self::DeleteUnchanged
      | Self::Harness
      | Self::Keep
      | Self::KeepAwake
      | Self::McpArgs { .. }
      | Self::McpCommand { .. }
      | Self::McpEnabled { .. }
      | Self::McpEnv { .. }
      | Self::McpHeader { .. }
      | Self::McpSecret { .. }
      | Self::McpUrl { .. }
      | Self::Reprobe
      | Self::SettleInactive
      | Self::StartFromRemote
      | Self::Suggestions
      | Self::Summaries
      | Self::TextHarness
      | Self::Titles => None,
    }
  }

  #[must_use]
  pub fn header(name: &str) -> bool {
    !name.is_empty()
      && name.len() <= Self::VARIABLE
      && name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
  }

  fn parse_harness(s: &str) -> Option<Self> {
    let (harness, rest) = s.strip_prefix("harness.")?.split_once('.')?;

    let harness = harness.parse::<HarnessName>().ok()?;

    let variable = |prefix: &str| {
      rest
        .strip_prefix(prefix)
        .filter(|variable| Self::variable(variable))
        .map(str::to_owned)
    };

    match rest {
      "args" => Some(Self::Args { harness }),
      "base" => Some(Self::Base { harness }),
      "enabled" => Some(Self::Enabled { harness }),
      "favorites" => Some(Self::Favorites { harness }),
      "hidden" => Some(Self::Hidden { harness }),
      "label" => Some(Self::Label { harness }),
      "program" => Some(Self::Program { harness }),
      "text-model" => Some(Self::TextModel { harness }),
      _ => {
        if let Some(option) = rest
          .strip_prefix("option.")
          .filter(|option| !option.is_empty())
        {
          return Some(Self::Option {
            harness,
            option: option.into(),
          });
        }

        if let Some(variable) = variable("env.") {
          return Some(Self::Env { harness, variable });
        }

        variable("secret.").map(|variable| Self::Secret { harness, variable })
      }
    }
  }

  fn parse_mcp(s: &str) -> Option<Self> {
    let (server, rest) = s.strip_prefix("mcp.")?.split_once('.')?;

    let server = server.parse::<McpName>().ok()?;

    match rest {
      "args" => Some(Self::McpArgs { server }),
      "command" => Some(Self::McpCommand { server }),
      "enabled" => Some(Self::McpEnabled { server }),
      "url" => Some(Self::McpUrl { server }),
      _ => {
        if let Some(header) = rest
          .strip_prefix("header.")
          .filter(|header| Self::header(header))
        {
          return Some(Self::McpHeader {
            header: header.into(),
            server,
          });
        }

        let variable = |prefix: &str| {
          rest
            .strip_prefix(prefix)
            .filter(|variable| Self::variable(variable))
            .map(str::to_owned)
        };

        if let Some(variable) = variable("env.") {
          return Some(Self::McpEnv { server, variable });
        }

        variable("secret.").map(|variable| Self::McpSecret { server, variable })
      }
    }
  }

  #[must_use]
  pub fn server(&self) -> Option<&McpName> {
    match self {
      Self::McpArgs { server }
      | Self::McpCommand { server }
      | Self::McpEnabled { server }
      | Self::McpEnv { server, .. }
      | Self::McpHeader { server, .. }
      | Self::McpSecret { server, .. }
      | Self::McpUrl { server } => Some(server),
      Self::Args { .. }
      | Self::Base { .. }
      | Self::BranchPrefix
      | Self::Cleanup
      | Self::DeleteInactive
      | Self::DeleteLogs
      | Self::DeleteMerged
      | Self::DeleteUnchanged
      | Self::Enabled { .. }
      | Self::Env { .. }
      | Self::Favorites { .. }
      | Self::Harness
      | Self::Hidden { .. }
      | Self::Keep
      | Self::KeepAwake
      | Self::Label { .. }
      | Self::Option { .. }
      | Self::Program { .. }
      | Self::Reprobe
      | Self::Secret { .. }
      | Self::SettleInactive
      | Self::StartFromRemote
      | Self::Suggestions
      | Self::Summaries
      | Self::TextHarness
      | Self::TextModel { .. }
      | Self::Titles => None,
    }
  }

  #[must_use]
  pub(crate) fn unit(kind: SettingKind) -> Option<Self> {
    match kind {
      SettingKind::BranchPrefix => Some(Self::BranchPrefix),
      SettingKind::Cleanup => Some(Self::Cleanup),
      SettingKind::DeleteInactive => Some(Self::DeleteInactive),
      SettingKind::DeleteLogs => Some(Self::DeleteLogs),
      SettingKind::DeleteMerged => Some(Self::DeleteMerged),
      SettingKind::DeleteUnchanged => Some(Self::DeleteUnchanged),
      SettingKind::Harness => Some(Self::Harness),
      SettingKind::Keep => Some(Self::Keep),
      SettingKind::KeepAwake => Some(Self::KeepAwake),
      SettingKind::Args
      | SettingKind::Base
      | SettingKind::Enabled
      | SettingKind::Env
      | SettingKind::Favorites
      | SettingKind::Hidden
      | SettingKind::Label
      | SettingKind::McpArgs
      | SettingKind::McpCommand
      | SettingKind::McpEnabled
      | SettingKind::McpEnv
      | SettingKind::McpHeader
      | SettingKind::McpSecret
      | SettingKind::McpUrl
      | SettingKind::Option
      | SettingKind::Program
      | SettingKind::Secret
      | SettingKind::TextModel => None,
      SettingKind::Reprobe => Some(Self::Reprobe),
      SettingKind::SettleInactive => Some(Self::SettleInactive),
      SettingKind::StartFromRemote => Some(Self::StartFromRemote),
      SettingKind::Suggestions => Some(Self::Suggestions),
      SettingKind::Summaries => Some(Self::Summaries),
      SettingKind::TextHarness => Some(Self::TextHarness),
      SettingKind::Titles => Some(Self::Titles),
    }
  }

  #[must_use]
  pub fn value(&self, raw: &str) -> SettingValue {
    self.definition().kind.value(raw)
  }

  #[must_use]
  pub fn variable(name: &str) -> bool {
    let mut chars = name.chars();

    name.len() <= Self::VARIABLE
      && chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
      && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
  }
}

impl Display for SettingKey {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let key = self.definition().key;

    let key = match (self.harness(), self.server()) {
      (Some(harness), _) => key.replace("{harness}", &harness.to_string()),
      (None, Some(server)) => key.replace("{server}", &server.to_string()),
      (None, None) => return write!(f, "{key}"),
    };

    match self {
      Self::Env { variable, .. }
      | Self::McpEnv { variable, .. }
      | Self::McpSecret { variable, .. }
      | Self::Secret { variable, .. } => {
        write!(f, "{}", key.replace("{variable}", variable))
      }
      Self::McpHeader { header, .. } => {
        write!(f, "{}", key.replace("{header}", header))
      }
      Self::Option { option, .. } => {
        write!(f, "{}", key.replace("{option}", option))
      }
      _ => write!(f, "{key}"),
    }
  }
}

impl FromStr for SettingKey {
  type Err = SettingKeyError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    SettingKind::iter()
      .filter(|kind| kind.definition().key == s)
      .find_map(Self::unit)
      .or_else(|| Self::parse_harness(s))
      .or_else(|| Self::parse_mcp(s))
      .context(setting_key_error::Unknown { key: s })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Option<SettingKey>) {
      assert_eq!(s.parse::<SettingKey>().ok(), expected);

      if let Some(expected) = expected {
        assert_eq!(expected.to_string(), s);
      }
    }

    let foo = || "foo".parse::<HarnessName>().unwrap();

    case("thread.harness", Some(SettingKey::Harness));
    case("worktree.branch-prefix", Some(SettingKey::BranchPrefix));
    case("worktree.cleanup", Some(SettingKey::Cleanup));
    case("worktree.delete-inactive", Some(SettingKey::DeleteInactive));
    case("logs.delete-old", Some(SettingKey::DeleteLogs));
    case("worktree.delete-merged", Some(SettingKey::DeleteMerged));
    case(
      "worktree.delete-unchanged",
      Some(SettingKey::DeleteUnchanged),
    );
    case("worktree.keep", Some(SettingKey::Keep));
    case("agents.keep-awake", Some(SettingKey::KeepAwake));
    case("harness.reprobe", Some(SettingKey::Reprobe));
    case("thread.settle-inactive", Some(SettingKey::SettleInactive));
    case(
      "worktree.start-from-remote",
      Some(SettingKey::StartFromRemote),
    );
    case(
      "harness.foo.option.bar.baz",
      Some(SettingKey::Option {
        harness: foo(),
        option: "bar.baz".into(),
      }),
    );
    case("text.harness", Some(SettingKey::TextHarness));
    case("text.suggestions", Some(SettingKey::Suggestions));
    case("text.summaries", Some(SettingKey::Summaries));
    case("text.titles", Some(SettingKey::Titles));
    case(
      "harness.foo.text-model",
      Some(SettingKey::TextModel { harness: foo() }),
    );
    case(
      "harness.foo.args",
      Some(SettingKey::Args { harness: foo() }),
    );
    case(
      "harness.foo.base",
      Some(SettingKey::Base { harness: foo() }),
    );
    case(
      "harness.foo.enabled",
      Some(SettingKey::Enabled { harness: foo() }),
    );
    case(
      "harness.foo.favorites",
      Some(SettingKey::Favorites { harness: foo() }),
    );
    case(
      "harness.foo.hidden",
      Some(SettingKey::Hidden { harness: foo() }),
    );
    case(
      "harness.foo.label",
      Some(SettingKey::Label { harness: foo() }),
    );
    case(
      "harness.foo.program",
      Some(SettingKey::Program { harness: foo() }),
    );
    case(
      "harness.foo.env._BAR0",
      Some(SettingKey::Env {
        harness: foo(),
        variable: "_BAR0".into(),
      }),
    );
    case(
      "harness.foo.secret.BAR",
      Some(SettingKey::Secret {
        harness: foo(),
        variable: "BAR".into(),
      }),
    );
    case(
      &format!("harness.foo.env.{}", "a".repeat(128)),
      Some(SettingKey::Env {
        harness: foo(),
        variable: "a".repeat(128),
      }),
    );
    case(&format!("harness.foo.env.{}", "a".repeat(129)), None);
    case("harness.foo.env.0BAR", None);
    case("harness.foo.env.BAR-BAZ", None);
    case("harness.foo.env.", None);
    case("harness.foo.secret.", None);
    case("harness.Foo.text-model", None);
    case("harness.foo.option.", None);
    case("harness.Foo.option.bar", None);
    case("harness.foo.bar", None);

    let foo = || "foo".parse::<McpName>().unwrap();

    case("mcp.foo.args", Some(SettingKey::McpArgs { server: foo() }));
    case(
      "mcp.foo.command",
      Some(SettingKey::McpCommand { server: foo() }),
    );
    case(
      "mcp.foo.enabled",
      Some(SettingKey::McpEnabled { server: foo() }),
    );
    case(
      "mcp.foo.env.BAR",
      Some(SettingKey::McpEnv {
        server: foo(),
        variable: "BAR".into(),
      }),
    );
    case(
      "mcp.foo.header.X-Bar_0",
      Some(SettingKey::McpHeader {
        header: "X-Bar_0".into(),
        server: foo(),
      }),
    );
    case(
      "mcp.foo.secret.BAR",
      Some(SettingKey::McpSecret {
        server: foo(),
        variable: "BAR".into(),
      }),
    );
    case("mcp.foo.url", Some(SettingKey::McpUrl { server: foo() }));
    case("mcp.foo.env.BAR-BAZ", None);
    case("mcp.foo.header.", None);
    case("mcp.foo.header.bar:baz", None);
    case("mcp.foo.bar", None);
    case("mcp.Foo.command", None);
    case("mcp.mikage.command", None);
    case("foo", None);

    assert_eq!(
      "foo".parse::<SettingKey>().unwrap_err().to_string(),
      "unknown setting `foo`",
    );
  }
}

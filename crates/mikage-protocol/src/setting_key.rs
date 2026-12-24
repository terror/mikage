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

  fn captures<'a>(template: &str, s: &'a str) -> Option<Vec<&'a str>> {
    let Some((literal, template)) = template.split_once('{') else {
      return (template == s).then(Vec::new);
    };

    let (_, template) = template.split_once('}')?;

    let s = s.strip_prefix(literal)?;

    let (parameter, s) = if template.is_empty() {
      (s, "")
    } else {
      s.split_at(s.find('.')?)
    };

    Some([vec![parameter], Self::captures(template, s)?].concat())
  }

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

  #[must_use]
  pub(crate) fn new(kind: SettingKind, parameters: &[&str]) -> Option<Self> {
    let harness = || parameters.first()?.parse::<HarnessName>().ok();

    let server = || parameters.first()?.parse::<McpName>().ok();

    let parameter = |valid: fn(&str) -> bool| {
      parameters
        .get(1)
        .filter(|parameter| valid(parameter))
        .map(|parameter| (*parameter).to_owned())
    };

    Some(match kind {
      SettingKind::Args => Self::Args {
        harness: harness()?,
      },
      SettingKind::Base => Self::Base {
        harness: harness()?,
      },
      SettingKind::BranchPrefix => Self::BranchPrefix,
      SettingKind::Cleanup => Self::Cleanup,
      SettingKind::DeleteInactive => Self::DeleteInactive,
      SettingKind::DeleteLogs => Self::DeleteLogs,
      SettingKind::DeleteMerged => Self::DeleteMerged,
      SettingKind::DeleteUnchanged => Self::DeleteUnchanged,
      SettingKind::Enabled => Self::Enabled {
        harness: harness()?,
      },
      SettingKind::Env => Self::Env {
        harness: harness()?,
        variable: parameter(Self::variable)?,
      },
      SettingKind::Favorites => Self::Favorites {
        harness: harness()?,
      },
      SettingKind::Harness => Self::Harness,
      SettingKind::Hidden => Self::Hidden {
        harness: harness()?,
      },
      SettingKind::Keep => Self::Keep,
      SettingKind::KeepAwake => Self::KeepAwake,
      SettingKind::Label => Self::Label {
        harness: harness()?,
      },
      SettingKind::McpArgs => Self::McpArgs { server: server()? },
      SettingKind::McpCommand => Self::McpCommand { server: server()? },
      SettingKind::McpEnabled => Self::McpEnabled { server: server()? },
      SettingKind::McpEnv => Self::McpEnv {
        server: server()?,
        variable: parameter(Self::variable)?,
      },
      SettingKind::McpHeader => Self::McpHeader {
        header: parameter(Self::header)?,
        server: server()?,
      },
      SettingKind::McpSecret => Self::McpSecret {
        server: server()?,
        variable: parameter(Self::variable)?,
      },
      SettingKind::McpUrl => Self::McpUrl { server: server()? },
      SettingKind::Option => Self::Option {
        harness: harness()?,
        option: parameter(|option| !option.is_empty())?,
      },
      SettingKind::Program => Self::Program {
        harness: harness()?,
      },
      SettingKind::Reprobe => Self::Reprobe,
      SettingKind::Secret => Self::Secret {
        harness: harness()?,
        variable: parameter(Self::variable)?,
      },
      SettingKind::SettleInactive => Self::SettleInactive,
      SettingKind::StartFromRemote => Self::StartFromRemote,
      SettingKind::Suggestions => Self::Suggestions,
      SettingKind::Summaries => Self::Summaries,
      SettingKind::TextHarness => Self::TextHarness,
      SettingKind::TextModel => Self::TextModel {
        harness: harness()?,
      },
      SettingKind::Titles => Self::Titles,
    })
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
      .find_map(|kind| {
        Self::new(kind, &Self::captures(kind.definition().key, s)?)
      })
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

    for kind in SettingKind::iter() {
      let key = SettingKey::new(kind, &["foo", "bar"]).unwrap();

      case(&key.to_string(), Some(key));
    }

    assert_eq!(
      "foo".parse::<SettingKey>().unwrap_err().to_string(),
      "unknown setting `foo`",
    );
  }
}

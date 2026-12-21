use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ConfigOption {
  pub category: Option<String>,
  pub current: String,
  pub id: String,
  pub name: String,
  pub values: Vec<ConfigValue>,
}

impl ConfigOption {
  const MODES: &[(&str, u8)] = &[
    ("acceptEdits", 2),
    ("agent", 3),
    ("agent-full-access", 4),
    ("auto", 3),
    ("build", 4),
    ("bypassPermissions", 4),
    ("default", 1),
    ("full-access", 4),
    ("manual", 1),
    ("plan", 0),
    ("read-only", 1),
    ("workspace-write", 2),
  ];

  pub fn ceiling<'a>(&'a self, value: &'a str) -> Option<&'a str> {
    if !self.is_mode()
      || self.values.iter().any(|candidate| candidate.value == value)
    {
      return Some(value);
    }

    let limit = Self::rank(value);

    let ranked = self.values.iter().filter_map(|candidate| {
      Some((Self::rank(&candidate.value)?, candidate.value.as_str()))
    });

    ranked
      .clone()
      .filter(|(access, _)| Some(*access) <= limit)
      .max()
      .or_else(|| ranked.min())
      .map(|(_, value)| value)
  }

  pub fn is_mode(&self) -> bool {
    self.category.as_deref() == Some("mode")
  }

  pub fn is_model(&self) -> bool {
    self.category.as_deref() == Some("model")
  }

  pub fn rank(mode: &str) -> Option<u8> {
    Self::MODES
      .iter()
      .find(|(name, _)| *name == mode)
      .map(|(_, rank)| *rank)
  }

  pub fn within(mode: &str, ceiling: &str) -> bool {
    matches!(
      (Self::rank(mode), Self::rank(ceiling)),
      (Some(mode), Some(ceiling)) if mode <= ceiling,
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn ceiling() {
    #[track_caller]
    fn case(
      category: &str,
      values: &[&str],
      value: &str,
      expected: Option<&str>,
    ) {
      let option = ConfigOption {
        category: Some(category.into()),
        current: String::new(),
        id: "foo".into(),
        name: "bar".into(),
        values: values
          .iter()
          .map(|value| ConfigValue {
            name: "baz".into(),
            value: (*value).into(),
          })
          .collect(),
      };

      assert_eq!(option.ceiling(value), expected);
    }

    let codex = ["read-only", "workspace-write", "agent", "agent-full-access"];

    case("mode", &["default", "plan"], "plan", Some("plan"));
    case("mode", &["foo"], "foo", Some("foo"));
    case("mode", &codex, "acceptEdits", Some("workspace-write"));
    case(
      "mode",
      &codex,
      "bypassPermissions",
      Some("agent-full-access"),
    );
    case("mode", &codex, "auto", Some("agent"));
    case("mode", &codex, "default", Some("read-only"));
    case("mode", &codex, "plan", Some("read-only"));
    case(
      "mode",
      &["default", "acceptEdits", "plan"],
      "foo",
      Some("plan"),
    );
    case("mode", &["foo", "bar"], "plan", None);
    case(
      "mode",
      &["full-access", "manual"],
      "bypassPermissions",
      Some("full-access"),
    );
    case("model", &["foo"], "bar", Some("bar"));
  }

  #[test]
  fn within() {
    #[track_caller]
    fn case(mode: &str, ceiling: &str, expected: bool) {
      assert_eq!(ConfigOption::within(mode, ceiling), expected);
    }

    case("plan", "default", true);
    case("default", "read-only", true);
    case("bypassPermissions", "acceptEdits", false);
    case("foo", "bypassPermissions", false);
    case("plan", "foo", false);
  }
}

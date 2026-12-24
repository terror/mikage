use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Permission {
  Auto,
  AutoAcceptEdits,
  FullAccess,
  Supervised,
}

impl Permission {
  pub(crate) const ALL: [Self; 4] = all![
    Self::Supervised,
    Self::AutoAcceptEdits,
    Self::Auto,
    Self::FullAccess,
  ];

  pub(crate) fn description(self) -> &'static str {
    match self {
      Self::Auto => "The agent approves routine actions; others still ask.",
      Self::AutoAcceptEdits => "Auto-approve edits, ask before other actions.",
      Self::FullAccess => "Allow commands and edits without prompts.",
      Self::Supervised => "Ask before commands and file changes.",
    }
  }

  pub(crate) fn icon(self) -> &'static Icon {
    match self {
      Self::Auto => &glyph::SHIELD_CHECK,
      Self::AutoAcceptEdits => &glyph::PENCIL,
      Self::FullAccess => &glyph::SHIELD_OFF,
      Self::Supervised => &glyph::LOCK,
    }
  }

  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Auto => "auto",
      Self::AutoAcceptEdits => "auto-accept-edits",
      Self::FullAccess => "full-access",
      Self::Supervised => "supervised",
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Auto => "Auto",
      Self::AutoAcceptEdits => "Auto-accept edits",
      Self::FullAccess => "Full access",
      Self::Supervised => "Supervised",
    }
  }

  pub(crate) fn of(value: &str) -> Option<Self> {
    match Access::of(value)? {
      Access::AcceptEdits => Some(Self::AutoAcceptEdits),
      Access::Auto => Some(Self::Auto),
      Access::Full => Some(Self::FullAccess),
      Access::Plan => None,
      Access::Supervised => Some(Self::Supervised),
    }
  }

  pub(crate) fn value(self, option: &ConfigOption) -> Option<&str> {
    option
      .values
      .iter()
      .map(|value| value.value.as_str())
      .find(|value| Self::of(value) == Some(self))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn of() {
    #[track_caller]
    fn case(value: &str, expected: Option<Permission>) {
      assert_eq!(Permission::of(value), expected);
    }

    case("plan", None);
    case("default", Some(Permission::Supervised));
    case("manual", Some(Permission::Supervised));
    case("workspace-write", Some(Permission::AutoAcceptEdits));
    case("auto", Some(Permission::Auto));
    case("bypassPermissions", Some(Permission::FullAccess));
    case("foo", None);
  }

  #[test]
  fn value() {
    let option = ConfigOption {
      category: Some(Category::Mode),
      current: "default".into(),
      id: "mode".into(),
      name: "Mode".into(),
      values: ["plan", "default", "acceptEdits", "bypassPermissions"]
        .into_iter()
        .map(|value| ConfigValue {
          name: "foo".into(),
          value: value.into(),
        })
        .collect(),
    };

    assert_eq!(
      Permission::ALL.map(|permission| permission.value(&option)),
      [
        Some("default"),
        Some("acceptEdits"),
        None,
        Some("bypassPermissions"),
      ],
    );
  }
}

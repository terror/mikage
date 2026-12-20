use super::*;

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Definition {
  pub default: Option<&'static str>,
  pub description: &'static str,
  pub key: &'static str,
  pub kind: Kind,
  pub label: &'static str,
  pub pane: Pane,
  pub risk: Risk,
  pub scopes: &'static [ScopeKind],
}

impl Definition {
  pub const ALL: [&Self; 3] = [&Self::HARNESS, &Self::OPTION, &Self::REPROBE];

  pub const HARNESS: Self = Self {
    default: Some(Settings::HARNESS),
    description: "The harness new threads start with.",
    key: "thread.harness",
    kind: Kind::Harness,
    label: "Default harness",
    pane: Pane::Threads,
    risk: Risk::Free,
    scopes: &[ScopeKind::Global, ScopeKind::Project],
  };

  pub const OPTION: Self = Self {
    default: None,
    description: "The value new threads give one of the harness's options. \
      Unset, the agent's own default applies.",
    key: "harness.{harness}.option.{option}",
    kind: Kind::Text,
    label: "Option default",
    pane: Pane::Threads,
    risk: Risk::Free,
    scopes: &[ScopeKind::Global, ScopeKind::Project],
  };

  pub const REPROBE: Self = Self {
    default: Some("5"),
    description: "How often serve checks every enabled harness again.",
    key: "harness.reprobe",
    kind: Kind::Minutes,
    label: "Re-check interval",
    pane: Pane::Providers,
    risk: Risk::Free,
    scopes: &[ScopeKind::Global],
  };

  #[must_use]
  pub fn default_value(&self) -> Option<SettingValue> {
    self.default.map(|default| self.kind.value(default))
  }
}

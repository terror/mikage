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
  pub fn all() -> impl Iterator<Item = &'static Self> {
    SettingKind::iter().map(SettingKind::definition)
  }

  #[must_use]
  pub fn default_value(&self) -> Option<SettingValue> {
    self.default.map(|default| self.kind.value(default))
  }
}

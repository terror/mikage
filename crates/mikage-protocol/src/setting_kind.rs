use super::*;

impl SettingKind {
  #[must_use]
  pub fn definition(self) -> &'static Definition {
    match self {
      Self::Harness => &Definition {
        default: Some(Settings::HARNESS),
        description: "The harness new threads start with.",
        key: "thread.harness",
        kind: Kind::Harness,
        label: "Default harness",
        pane: Pane::Threads,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::Option => &Definition {
        default: None,
        description: "The value new threads give one of the harness's options. \
          Unset, the agent's own default applies.",
        key: "harness.{harness}.option.{option}",
        kind: Kind::Text,
        label: "Option default",
        pane: Pane::Threads,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::Reprobe => &Definition {
        default: Some("5"),
        description: "How often serve checks every enabled harness again.",
        key: "harness.reprobe",
        kind: Kind::Minutes,
        label: "Re-check interval",
        pane: Pane::Providers,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global],
      },
    }
  }
}

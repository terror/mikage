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
      Self::Summaries => &Definition {
        default: Some("true"),
        description: "Whether a small model labels each finished group of \
          agent steps with a short summary.",
        key: "text.summaries",
        kind: Kind::Bool,
        label: "Generated summaries",
        pane: Pane::Threads,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::TextHarness => &Definition {
        default: None,
        description: "The harness that writes titles and summaries. Unset, \
          each thread's own harness does. Another vendor's harness sees the \
          first prompt and the titles of tool calls.",
        key: "text.harness",
        kind: Kind::Harness,
        label: "Text generation harness",
        pane: Pane::Threads,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::TextModel => &Definition {
        default: None,
        description: "The model the harness writes titles and summaries \
          with. Unset, the harness's default text model applies.",
        key: "harness.{harness}.text-model",
        kind: Kind::Text,
        label: "Text generation model",
        pane: Pane::Providers,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::Titles => &Definition {
        default: Some("true"),
        description: "Whether a small model titles new threads from their \
          first prompt.",
        key: "text.titles",
        kind: Kind::Bool,
        label: "Generated titles",
        pane: Pane::Threads,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
    }
  }
}

use super::*;

impl SettingKind {
  #[must_use]
  pub fn definition(self) -> &'static Definition {
    match self {
      Self::Args => &Definition {
        default: None,
        description: "The arguments the harness's program starts with, as a \
          JSON array. Unset, the built-in arguments apply.",
        key: "harness.{harness}.args",
        kind: Kind::List,
        label: "Launch arguments",
        pane: Pane::Providers,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global],
      },
      Self::Base => &Definition {
        default: None,
        description: "The built-in harness an added one copies: its driver, \
          program, arguments and environment. Unset, an added harness is a \
          local ACP command.",
        key: "harness.{harness}.base",
        kind: Kind::Harness,
        label: "Driver",
        pane: Pane::Providers,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global],
      },
      Self::BranchPrefix => &Definition {
        default: Some(BranchPrefix::DEFAULT),
        description: "Starts the branch of each new worktree, before a name \
          made from the thread's title. For example, mikage or mikage/ \
          produces mikage/add-search. Leave empty for no prefix.",
        key: "worktree.branch-prefix",
        kind: Kind::BranchPrefix,
        label: "Branch prefix",
        pane: Pane::Worktrees,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::Cleanup => &Definition {
        default: None,
        description: "Whether this project's worktrees are cleaned up with \
          the rules for all projects, never, or with its own rules. Unset, \
          the rules for all projects apply.",
        key: "worktree.cleanup",
        kind: Kind::Cleanup,
        label: "Automatic worktree cleanup",
        pane: Pane::Worktrees,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Project],
      },
      Self::DeleteInactive => &Definition {
        default: None,
        description: "Remove worktrees after their threads have been \
          inactive for this many days. Branches and thread history are kept.",
        key: "worktree.delete-inactive",
        kind: Kind::Days,
        label: "Delete inactive worktrees",
        pane: Pane::Worktrees,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::DeleteLogs => &Definition {
        default: Some("30"),
        description: "Delete an agent session's logs this many days after it \
          ends. Current logs are kept.",
        key: "logs.delete-old",
        kind: Kind::Days,
        label: "Delete old logs",
        pane: Pane::General,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global],
      },
      Self::DeleteMerged => &Definition {
        default: Some("false"),
        description: "Remove worktrees and their branches once the branch's \
          commits are included in the default branch.",
        key: "worktree.delete-merged",
        kind: Kind::Bool,
        label: "Delete merged worktrees",
        pane: Pane::Worktrees,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::DeleteUnchanged => &Definition {
        default: Some("false"),
        description: "Remove worktrees with no commits beyond the default \
          branch. This applies only to settled or archived threads.",
        key: "worktree.delete-unchanged",
        kind: Kind::Bool,
        label: "Delete unchanged worktrees",
        pane: Pane::Worktrees,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::Enabled => &Definition {
        default: None,
        description: "Whether the harness is probed and offered for new \
          work. Unset, built-in harnesses follow their default and added ones \
          are on.",
        key: "harness.{harness}.enabled",
        kind: Kind::Bool,
        label: "Enabled",
        pane: Pane::Providers,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global],
      },
      Self::Env => &Definition {
        default: None,
        description: "An environment variable the harness starts with. \
          Unset, the built-in value applies, if any.",
        key: "harness.{harness}.env.{variable}",
        kind: Kind::Variable,
        label: "Environment variable",
        pane: Pane::Providers,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global],
      },
      Self::Favorites => &Definition {
        default: None,
        description: "Models starred in the picker, as a JSON array of model \
          values.",
        key: "harness.{harness}.favorites",
        kind: Kind::List,
        label: "Favorite models",
        pane: Pane::Providers,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global],
      },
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
      Self::Hidden => &Definition {
        default: None,
        description: "Models left out of the picker, as a JSON array of model \
          values.",
        key: "harness.{harness}.hidden",
        kind: Kind::List,
        label: "Hidden models",
        pane: Pane::Providers,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global],
      },
      Self::Keep => &Definition {
        default: Some("uncommitted"),
        description: "Which local changes keep a worktree from being \
          removed: uncommitted changes, edited tracked files, or any local \
          files except node_modules.",
        key: "worktree.keep",
        kind: Kind::Keep,
        label: "Keep worktrees with local changes",
        pane: Pane::Worktrees,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::KeepAwake => &Definition {
        default: Some("true"),
        description: "Stop the computer from going to sleep while agents are \
          working, and let it sleep once they finish. Closing a laptop lid \
          still puts it to sleep.",
        key: "agents.keep-awake",
        kind: Kind::Bool,
        label: "Keep awake while agents work",
        pane: Pane::General,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global],
      },
      Self::Label => &Definition {
        default: None,
        description: "The name the app shows for the harness.",
        key: "harness.{harness}.label",
        kind: Kind::Text,
        label: "Display name",
        pane: Pane::Providers,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global],
      },
      Self::McpArgs => &Definition {
        default: None,
        description: "The arguments an MCP server's command starts with, as \
          a JSON array.",
        key: "mcp.{server}.args",
        kind: Kind::List,
        label: "Arguments",
        pane: Pane::Tools,
        risk: Risk::Owner,
        scopes: &[ScopeKind::Global],
      },
      Self::McpCommand => &Definition {
        default: None,
        description: "The executable that runs an MCP server over stdin and \
          stdout, a name on PATH or a path. Every new agent session gets the \
          server beside mikage's own.",
        key: "mcp.{server}.command",
        kind: Kind::Text,
        label: "Command",
        pane: Pane::Tools,
        risk: Risk::Owner,
        scopes: &[ScopeKind::Global],
      },
      Self::McpEnabled => &Definition {
        default: None,
        description: "Whether new agent sessions get the MCP server. Unset, \
          they do.",
        key: "mcp.{server}.enabled",
        kind: Kind::Bool,
        label: "Enabled",
        pane: Pane::Tools,
        risk: Risk::Owner,
        scopes: &[ScopeKind::Global],
      },
      Self::McpEnv => &Definition {
        default: None,
        description: "An environment variable an MCP server's command starts \
          with.",
        key: "mcp.{server}.env.{variable}",
        kind: Kind::Variable,
        label: "Environment variable",
        pane: Pane::Tools,
        risk: Risk::Owner,
        scopes: &[ScopeKind::Global],
      },
      Self::McpHeader => &Definition {
        default: None,
        description: "A header sent to an MCP server's URL, whose value serve \
          keeps in DATA/secrets.json instead of the event log.",
        key: "mcp.{server}.header.{header}",
        kind: Kind::Secret,
        label: "Header",
        pane: Pane::Tools,
        risk: Risk::Owner,
        scopes: &[ScopeKind::Global],
      },
      Self::McpSecret => &Definition {
        default: None,
        description: "An environment variable an MCP server's command starts \
          with, whose value serve keeps in DATA/secrets.json instead of the \
          event log.",
        key: "mcp.{server}.secret.{variable}",
        kind: Kind::Secret,
        label: "Secret variable",
        pane: Pane::Tools,
        risk: Risk::Owner,
        scopes: &[ScopeKind::Global],
      },
      Self::McpUrl => &Definition {
        default: None,
        description: "The address of an MCP server reached over streamable \
          HTTP. Every new session of an agent that supports it gets the \
          server beside mikage's own.",
        key: "mcp.{server}.url",
        kind: Kind::Url,
        label: "URL",
        pane: Pane::Tools,
        risk: Risk::Owner,
        scopes: &[ScopeKind::Global],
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
      Self::Program => &Definition {
        default: None,
        description: "The executable the harness runs, a name on PATH or a \
          path. Unset, the built-in program applies.",
        key: "harness.{harness}.program",
        kind: Kind::Text,
        label: "Binary path",
        pane: Pane::Providers,
        risk: Risk::Ask,
        scopes: &[ScopeKind::Global],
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
      Self::Secret => &Definition {
        default: None,
        description: "An environment variable the harness starts with, whose \
          value serve keeps in DATA/secrets.json instead of the event log.",
        key: "harness.{harness}.secret.{variable}",
        kind: Kind::Secret,
        label: "Secret variable",
        pane: Pane::Providers,
        risk: Risk::Owner,
        scopes: &[ScopeKind::Global],
      },
      Self::SettleInactive => &Definition {
        default: Some("7"),
        description: "Move threads to Settled after this many days without \
          activity. Sending a message brings one back.",
        key: "thread.settle-inactive",
        kind: Kind::Days,
        label: "Settle inactive threads",
        pane: Pane::Threads,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::StartFromRemote => &Definition {
        default: Some("true"),
        description: "Uses the latest commit of the base branch's tracked \
          remote branch, even if its name differs. Otherwise uses the \
          same-named branch on origin. Uses your local branch if that remote \
          branch is missing or cannot be fetched.",
        key: "worktree.start-from-remote",
        kind: Kind::Bool,
        label: "Start from remote",
        pane: Pane::Worktrees,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::Suggestions => &Definition {
        default: Some("true"),
        description: "Show a predicted next message in the empty composer \
          after a turn. Tab uses it. Each one is an extra request to the \
          harness that writes titles.",
        key: "text.suggestions",
        kind: Kind::Bool,
        label: "Suggest next prompt",
        pane: Pane::Threads,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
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
        description: "The harness that writes titles, summaries and \
          suggested prompts. Unset, each thread's own harness does. Another \
          vendor's harness sees your prompts, the agent's answers and the \
          titles of tool calls.",
        key: "text.harness",
        kind: Kind::Harness,
        label: "Text generation harness",
        pane: Pane::Threads,
        risk: Risk::Free,
        scopes: &[ScopeKind::Global, ScopeKind::Project],
      },
      Self::TextModel => &Definition {
        default: None,
        description: "The model the harness writes titles, summaries and \
          suggested prompts with. Unset, the harness's default text model \
          applies.",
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

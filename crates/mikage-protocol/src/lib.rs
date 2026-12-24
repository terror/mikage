use {
  camino::{Utf8Path, Utf8PathBuf},
  chrono::{DateTime, SecondsFormat, TimeZone, Utc},
  croner::parser::{CronParser, Seconds, Year},
  serde::{Deserialize, Serialize},
  serde_with::{DeserializeFromStr, SerializeDisplay, skip_serializing_none},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Display, Formatter},
    net::{AddrParseError, SocketAddr},
    num::NonZeroU32,
    ops::{Add, AddAssign, Range, Sub},
    str::FromStr,
    time::{Duration, SystemTime, UNIX_EPOCH},
  },
  strum::{
    EnumDiscriminants, EnumIter, IntoEnumIterator, IntoStaticStr, VariantNames,
  },
  uuid::Uuid,
};

use self::{approvals::Approvals, runs::Runs};

#[cfg(any(test, feature = "fixture"))]
pub use self::history::History;

pub use self::{
  access::Access, agent_event::AgentEvent, approval::Approval,
  approval_id::ApprovalId, approval_option::ApprovalOption,
  approval_option_kind::ApprovalOptionKind,
  approval_response::ApprovalResponse, approval_state::ApprovalState,
  attachment::Attachment, attachment_error::AttachmentError,
  attachment_id::AttachmentId, attachment_refusal::AttachmentRefusal,
  auth_kind::AuthKind, auth_method::AuthMethod, automation::Automation,
  automation_id::AutomationId, automation_spec::AutomationSpec,
  automation_state::AutomationState, branch_name::BranchName,
  branch_name_error::BranchNameError, branch_prefix::BranchPrefix,
  branch_prefix_error::BranchPrefixError, bytes::Bytes,
  capabilities::Capabilities, capability::Capability, capacity::Capacity,
  category::Category, change::Change, check_state::CheckState, checks::Checks,
  cleanup::Cleanup, cleanup_entry::CleanupEntry, cleanup_id::CleanupId,
  cleanup_outcome::CleanupOutcome, client_message::ClientMessage,
  clone_id::CloneId, clone_stage::CloneStage, clone_state::CloneState,
  clone_url::CloneUrl, clone_url_error::CloneUrlError, command::Command,
  command_id::CommandId, commit_phase::CommitPhase, commit_state::CommitState,
  compaction_state::CompactionState, config_option::ConfigOption,
  config_value::ConfigValue, context_window::ContextWindow, cost::Cost,
  cron::Cron, cron_error::CronError, definition::Definition,
  delivery::Delivery, diff_options::DiffOptions, diff_scope::DiffScope,
  error_chain::ErrorChain, event::Event, exposure::Exposure,
  file_change::FileChange, file_contents::FileContents, file_diff::FileDiff,
  fork::Fork, harness_info::HarnessInfo, harness_name::HarnessName,
  harness_name_error::HarnessNameError, hello::Hello, item::Item, job::Job,
  job_kind::JobKind, keep::Keep, kind::Kind, link::Link, link_error::LinkError,
  linked_prompt::LinkedPrompt, loopback::Loopback,
  loopback_error::LoopbackError, machine::Machine, mcp_name::McpName,
  mcp_name_error::McpNameError, mcp_server_info::McpServerInfo,
  mcp_transport::McpTransport, notification::Notification, open::Open,
  origin::Origin, pane::Pane, placement::Placement, plan_entry::PlanEntry,
  plan_status::PlanStatus, probe::Probe, probe_status::ProbeStatus,
  progress::Progress, project::Project, project_clone::ProjectClone,
  project_id::ProjectId, prompt_text::PromptText,
  prompt_text_error::PromptTextError, publish::Publish,
  pull_request::PullRequest, pull_request_state::PullRequestState,
  pull_request_status::PullRequestStatus, queue_state::QueueState,
  quota::Quota, quota_entry::QuotaEntry, quota_meter::QuotaMeter,
  quota_pool::QuotaPool, quota_state::QuotaState, record::Record,
  reduction::Reduction, resolved::Resolved, response::Response,
  response::ResponseKind, resume_when::ResumeWhen, retry::Retry,
  retry_state::RetryState, review_comment_id::ReviewCommentId,
  review_decision::ReviewDecision, risk::Risk, rules::Rules, run::Run,
  run_id::RunId, run_state::RunState, schedule::Schedule, scope::Scope,
  scope::ScopeKind, scope_error::ScopeError, send_mode::SendMode,
  server_message::ServerMessage, session::Session, session_id::SessionId,
  session_state::SessionState, setting_key::SettingKey,
  setting_key::SettingKind, setting_key_error::SettingKeyError,
  setting_value::SettingValue, settings::Settings, setup::Setup,
  setup_stage::SetupStage, setup_tail::SetupTail, skew::Skew,
  slash_command::SlashCommand, stage_kind::StageKind,
  stage_status::StageStatus, state::State, state_error::StateError,
  stop_reason::StopReason, support::Support, sync_kind::SyncKind, tail::Tail,
  task::Task, task_id::TaskId, task_outcome::TaskOutcome,
  task_state::TaskState, thread::Thread, thread_id::ThreadId,
  thread_state::ThreadState, timestamp::Timestamp,
  timestamp_error::TimestampError, tokens::Tokens,
  tool_call_status::ToolCallStatus, tool_content::ToolContent,
  tool_detail::ToolDetail, tool_kind::ToolKind, transcript::Transcript,
  transport::Transport, update::Update, upstream::Upstream, usage::Usage,
  usage_entry::UsageEntry, usage_limit::UsageLimit, usage_total::UsageTotal,
  workspace::Workspace, worktree_request::WorktreeRequest,
  worktree_stage::WorktreeStage, worktree_state::WorktreeState,
};

#[macro_use]
mod macros;

mod access;
mod agent_event;
mod approval;
mod approval_id;
mod approval_option;
mod approval_option_kind;
mod approval_response;
mod approval_state;
mod approvals;
mod attachment;
mod attachment_error;
mod attachment_id;
mod attachment_refusal;
mod auth_kind;
mod auth_method;
mod automation;
mod automation_id;
mod automation_spec;
mod automation_state;
mod branch_name;
mod branch_name_error;
mod branch_prefix;
mod branch_prefix_error;
mod bytes;
mod capabilities;
mod capability;
mod capacity;
mod category;
mod change;
mod check_state;
mod checks;
mod cleanup;
mod cleanup_entry;
mod cleanup_id;
mod cleanup_outcome;
mod client_message;
mod clone_id;
mod clone_stage;
mod clone_state;
mod clone_url;
mod clone_url_error;
mod command;
mod command_id;
mod commit_phase;
mod commit_state;
mod compaction_state;
mod config_option;
mod config_value;
mod context_window;
mod cost;
mod cron;
mod cron_error;
mod definition;
mod delivery;
mod diff_options;
mod diff_scope;
mod error_chain;
mod event;
mod exposure;
mod file_change;
mod file_contents;
mod file_diff;
mod fork;
mod harness_info;
mod harness_name;
mod harness_name_error;
mod hello;
#[cfg(any(test, feature = "fixture"))]
mod history;
mod item;
mod job;
mod job_kind;
mod keep;
mod kind;
mod link;
mod link_error;
mod linked_prompt;
mod loopback;
mod loopback_error;
mod machine;
mod mcp_name;
mod mcp_name_error;
mod mcp_server_info;
mod mcp_transport;
mod notification;
mod open;
mod origin;
mod pane;
mod placement;
mod plan_entry;
mod plan_status;
mod probe;
mod probe_status;
mod progress;
mod project;
mod project_clone;
mod project_id;
mod prompt_text;
mod prompt_text_error;
mod publish;
mod pull_request;
mod pull_request_state;
mod pull_request_status;
mod queue_state;
mod quota;
mod quota_entry;
mod quota_meter;
mod quota_pool;
mod quota_state;
mod record;
mod reduction;
mod resolved;
mod response;
mod response_kind;
mod resume_when;
mod retry;
mod retry_state;
mod review_comment_id;
mod review_decision;
mod risk;
mod rules;
mod run;
mod run_id;
mod run_state;
mod runs;
mod schedule;
mod scope;
mod scope_error;
mod send_mode;
mod server_message;
mod session;
mod session_id;
mod session_state;
mod setting_key;
mod setting_key_error;
mod setting_kind;
mod setting_value;
mod settings;
mod setup;
mod setup_stage;
mod setup_tail;
mod skew;
mod slash_command;
mod stage_kind;
mod stage_status;
mod state;
mod state_error;
mod stop_reason;
mod support;
mod sync_kind;
mod tail;
mod task;
mod task_id;
mod task_outcome;
mod task_state;
mod thread;
mod thread_id;
mod thread_state;
mod timestamp;
mod timestamp_error;
mod tokens;
mod tool_call_status;
mod tool_content;
mod tool_detail;
mod tool_kind;
mod transcript;
mod transport;
mod update;
mod upstream;
mod usage;
mod usage_entry;
mod usage_limit;
mod usage_total;
mod workspace;
mod worktree_request;
mod worktree_stage;
mod worktree_state;

pub const HEARTBEAT: Duration = Duration::from_secs(15);

pub const TOKEN_FILE: &str = "token";

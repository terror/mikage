use {
  self::{
    abort::Abort, accepted::Accepted, clear_queue::ClearQueue,
    command_entry::CommandEntry, commands::Commands,
    compaction_result::CompactionResult, content::Content, current::Current,
    damaged::Damaged, dialog::Dialog, dialog_answer::DialogAnswer,
    dialog_method::DialogMethod, disposition::Disposition, envelope::Envelope,
    extension_ui_response::ExtensionUiResponse,
    get_available_models::GetAvailableModels,
    get_available_thinking_levels::GetAvailableThinkingLevels,
    get_commands::GetCommands, get_last_assistant_text::GetLastAssistantText,
    get_state::GetState, handoff::Handoff, image::Image,
    last_assistant_text::LastAssistantText, message::Message, model::Model,
    models::Models, pi_command::PiCommand, pi_cost::PiCost, pi_mode::PiMode,
    pi_session::PiSession, pi_stop_reason::PiStopReason, pi_tool::PiTool,
    pi_usage::PiUsage, prompt::Prompt, pump::Pump, record::Record,
    response::Response, role::Role, rpc::Rpc, sending::Sending,
    set_model::SetModel, set_thinking_level::SetThinkingLevel, spawn::Spawn,
    state::State, steer::Steer, steer_state::SteerState,
    thinking_levels::ThinkingLevels, tool_result::ToolResult, update::Update,
  },
  camino::{FromPathBufError, Utf8PathBuf},
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalOption, ApprovalOptionKind,
    ApprovalResponse, AuthKind, AuthMethod, Capabilities, Capability, Category,
    CompactionState, ConfigOption, ConfigValue, Cost, ErrorChain, Probe,
    ProbeStatus, Reduction, Retry, RetryState, RunId, SlashCommand, StopReason,
    Tokens, ToolCallStatus, ToolContent, ToolDetail, ToolKind, Usage,
  },
  mikage_provider::{
    Ask, BoxError, BoxFuture, Controls, Driver, Generation, Harness, Lines,
    Mcp, McpServer, OpenSession, Opened, Pending, Reader, Requests, Session,
    Spawner, Stderr, Supervisor, Turn, TurnInput, TurnOutcome, Turns, Worker,
    Writer, command_line,
  },
  serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
  },
  serde_json::Value,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::{BTreeMap, VecDeque},
    fs::{File, Permissions},
    future,
    io::{self, Write},
    mem,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::Path,
    pin::Pin,
    str::FromStr,
    sync::{Arc, Mutex},
    time::Duration,
  },
  strum::{Display, EnumIter, EnumString, IntoEnumIterator},
  tempfile::TempDir,
  tokio::{
    io::AsyncWriteExt,
    process::Command,
    sync::{mpsc, oneshot},
    task::JoinHandle,
  },
};

pub use self::{error::Error, pi::Pi};

mod abort;
mod accepted;
mod clear_queue;
mod command_entry;
mod commands;
mod compaction_result;
mod content;
mod current;
mod damaged;
mod dialog;
mod dialog_answer;
mod dialog_method;
mod disposition;
mod envelope;
mod error;
mod extension_ui_response;
#[cfg(any(test, feature = "fake"))]
pub mod fake;
mod get_available_models;
mod get_available_thinking_levels;
mod get_commands;
mod get_last_assistant_text;
mod get_state;
mod handoff;
mod image;
mod last_assistant_text;
mod message;
mod model;
mod models;
mod normalize;
mod pi;
mod pi_command;
mod pi_cost;
mod pi_mode;
mod pi_session;
mod pi_stop_reason;
mod pi_tool;
mod pi_usage;
mod prompt;
mod pump;
mod record;
mod response;
mod role;
mod rpc;
mod sending;
mod set_model;
mod set_thinking_level;
mod spawn;
mod state;
mod steer;
mod steer_state;
mod thinking_levels;
mod tool_result;
mod update;

type Accepting = Pin<Box<dyn Future<Output = Result<Option<Accepted>>> + Send>>;

type Result<T = (), E = Error> = std::result::Result<T, E>;

type Waiter = oneshot::Sender<Result<Response, serde_json::Error>>;

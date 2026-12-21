use {
  self::{
    arguments::Arguments,
    drivers::Drivers,
    error::Error,
    functions::{absolute, json, repository},
    harness_config::HarnessConfig,
    harness_override::HarnessOverride,
    remote::Remote,
    subcommand::Subcommand,
    text_override::TextOverride,
    tools::Tools,
  },
  camino::{Utf8Path, Utf8PathBuf},
  clap::{Args, Parser},
  mikage_client::{Client, Feed, Subscription},
  mikage_mcp::{Caller, Credentials, Listener},
  mikage_orchestration::{Orchestrator, Timing, ToolServer},
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalOption, ApprovalResponse, Attachment,
    AttachmentError, Automation, AutomationId, AutomationSpec, Change,
    CommitState, Cron, Definition, Event, Exposure, HEARTBEAT, HarnessName,
    Item, Notification, Probe, Project, ProjectId, PromptText, Record,
    Resolved, Run, RunId, RunState, Schedule, Scope, ServerMessage, SessionId,
    SessionState, SettingKey, SettingValue, State, StateError, Tail, Thread,
    ThreadId, ThreadState, Timestamp, Update,
  },
  mikage_provider::{
    BoxFuture, Driver, DriverKind, Generation, Harness, Instructions, Mcp,
    OpenSession, Opened, ProcessGroup, TextCommand, Versions,
  },
  mikage_provider_acp::Acp,
  mikage_provider_pi::Pi,
  mikage_server::{Server, Token},
  serde::{Deserialize, Serialize},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::BTreeMap,
    env, fs,
    io::{self, Write},
    net::SocketAddr,
    num::NonZeroU32,
    process::ExitCode,
    sync::Arc,
    time::Duration,
  },
  tokio::{
    io::{AsyncBufReadExt, BufReader},
    sync::mpsc::UnboundedReceiver,
  },
};

mod arguments;
mod drivers;
mod error;
mod functions;
mod harness_config;
mod harness_override;
mod remote;
mod subcommand;
mod text_override;
mod tools;

type Result<T = (), E = Error> = std::result::Result<T, E>;

const ADDRESS: &str = "127.0.0.1:7271";

const MCP_ADDRESS: &str = "127.0.0.1:0";

pub fn run() -> ExitCode {
  if let Err(error) = Arguments::parse().run() {
    eprintln!("error: {error}");

    let mut source = std::error::Error::source(&error);

    while let Some(error) = source {
      eprintln!("       └─ {error}");
      source = error.source();
    }

    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}

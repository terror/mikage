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
  mikage_client::{ADDRESS, ADDRESS_ENV, Client, DATA_ENV, Feed, Subscription},
  mikage_mcp::{Caller, Credentials, Listener},
  mikage_orchestration::{OldLog, Orchestrator, Timing, ToolServer},
  mikage_protocol::{
    AgentEvent, Approval, ApprovalId, ApprovalOption, ApprovalResponse,
    Attachment, AttachmentError, AutomationId, AutomationSpec, Bytes, Change,
    Command, CommitState, Cron, Definition, Event, Exposure, HEARTBEAT,
    HarnessName, Item, Job, Loopback, Notification, Origin, Placement, Probe,
    Progress, Project, ProjectId, PromptText, Publish, QueueState, Record,
    Resolved, ResumeWhen, Run, RunId, RunState, Schedule, Scope, SendMode,
    ServerMessage, SessionId, SettingKey, SettingValue, State, StateError,
    Tail, Thread, ThreadId, ThreadState, Timestamp, Update, UsageLimit,
    UsageTotal, WorktreeState,
  },
  mikage_provider::{
    BoxError, BoxFuture, Driver, DriverKind, Generation, Harness, Instructions,
    Mcp, OpenSession, Opened, Process, TextCommand, Versions,
  },
  mikage_provider_acp::Acp,
  mikage_provider_pi::Pi,
  mikage_server::{Server, Token},
  serde::{Deserialize, Serialize},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::{BTreeMap, VecDeque},
    env, fs,
    io::{self, Write},
    net::SocketAddr,
    num::NonZeroU32,
    pin::pin,
    process::{ExitCode, Stdio},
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

use {
  self::{
    acp_session::AcpSession, background_task::BackgroundTask, damaged::Damaged,
    envelope::Envelope, notice::Notice, one_shot::OneShot, pending::Pending,
    pump::Pump, throwaway::Throwaway, work::Work, writer::Writer,
  },
  agent_client_protocol_schema::v1::{
    AGENT_METHOD_NAMES, CLIENT_METHOD_NAMES, Request, RequestId, Response,
  },
  camino::{FromPathBufError, Utf8Path, Utf8PathBuf},
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalOption, ApprovalOptionKind,
    ApprovalResponse, AuthKind, AuthMethod, Capabilities, Capability, Category,
    ConfigOption, ConfigValue, ContextWindow, Cost, ErrorChain, Job, JobKind,
    PlanEntry, PlanStatus, Probe, ProbeStatus, Quota, QuotaMeter, QuotaPool,
    QuotaState, RunId, SlashCommand, StopReason, Timestamp, Tokens,
    ToolCallStatus, ToolContent, ToolDetail, ToolKind, Usage,
  },
  mikage_provider::{
    BoxError, BoxFuture, Content, Controls, Driver, Generation, Harness,
    Instructions, Mcp, OpenSession, Opened, Process, ProviderEvent, Resume,
    Session, TextCommand, TurnInput, TurnOutcome, Worker, command_line,
  },
  serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
  },
  serde_json::{Value, json},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::{BTreeMap, HashMap, VecDeque},
    fs::{self, File},
    future, io, mem,
    pin::Pin,
    process::{ExitStatus, Stdio},
    string::FromUtf8Error,
    sync::{
      Arc, Mutex,
      atomic::{AtomicI64, Ordering},
    },
    time::Duration,
  },
  tempfile::TempDir,
  tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader},
    process::Command,
    sync::{mpsc, oneshot},
    task::JoinHandle,
  },
};

pub use {
  self::{
    acp::Acp, agent::Agent, answer::Answer, client::Client,
    connection::Connection, error::Error, inbox::Inbox, incoming::Incoming,
    method::Method, normalize::Normalize, notification::Notification,
    permission::Permission,
  },
  agent_client_protocol_schema::{ProtocolVersion, v1},
};

mod acp;
mod acp_session;
mod agent;
mod answer;
mod background_task;
mod client;
mod connection;
mod damaged;
mod envelope;
mod error;
mod inbox;
mod incoming;
mod method;
mod normalize;
mod notice;
mod notification;
mod one_shot;
mod pending;
mod permission;
mod pump;
mod throwaway;
mod work;
mod writer;

type Modes = Arc<Mutex<Option<v1::SessionModeState>>>;

type Permissions = Arc<Mutex<HashMap<ApprovalId, Permission>>>;

type PromptFuture = Pin<Box<dyn Future<Output = Result<Answer, Error>> + Send>>;

type Result<T = (), E = Error> = std::result::Result<T, E>;

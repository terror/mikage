use {
  self::{
    acp_session::AcpSession, envelope::Envelope, pending::Pending, pump::Pump,
    writer::Writer,
  },
  agent_client_protocol_schema::v1::{
    AGENT_METHOD_NAMES, CLIENT_METHOD_NAMES, Request, RequestId, Response,
  },
  camino::Utf8PathBuf,
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalOption, ApprovalOptionKind,
    ApprovalResponse, AuthKind, AuthMethod, Capabilities, Capability,
    ConfigOption, ConfigValue, PlanEntry, PlanStatus, Probe, ProbeStatus,
    RunId, SlashCommand, StopReason, ToolCallStatus, ToolContent, ToolDetail,
    ToolKind,
  },
  mikage_provider::{
    BoxFuture, Content, Controls, Driver, ErrorChain, Harness, Instructions,
    Mcp, OpenSession, Opened, ProcessGroup, ProviderEvent, Session, SpawnExt,
    TurnInput, TurnOutcome, Worker, command_line,
  },
  serde::{Deserialize, Serialize, de::DeserializeOwned},
  serde_json::Value,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::{BTreeMap, HashMap},
    fs::File,
    io,
    pin::Pin,
    process::Stdio,
    sync::{
      Arc, Mutex,
      atomic::{AtomicI64, Ordering},
    },
    time::Duration,
  },
  tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader},
    process::{Child, Command},
    sync::{mpsc, oneshot},
  },
};

pub use {
  self::{
    acp::Acp, agent::Agent, client::Client, connection::Connection,
    error::Error, inbox::Inbox, incoming::Incoming, method::Method,
    normalize::Normalize, notification::Notification, permission::Permission,
  },
  agent_client_protocol_schema::{ProtocolVersion, v1},
};

mod acp;
mod acp_session;
mod agent;
mod client;
mod connection;
mod envelope;
mod error;
mod inbox;
mod incoming;
mod method;
mod normalize;
mod notification;
mod pending;
mod permission;
mod pump;
mod writer;

type Modes = Arc<Mutex<Option<v1::SessionModeState>>>;

type Permissions = Arc<Mutex<HashMap<ApprovalId, Permission>>>;

type PromptFuture =
  Pin<Box<dyn Future<Output = Result<v1::PromptResponse, Error>> + Send>>;

type Result<T = (), E = Error> = std::result::Result<T, E>;

use {
  self::{envelope::Envelope, pending::Pending, writer::Writer},
  agent_client_protocol_schema::v1::{
    AGENT_METHOD_NAMES, CLIENT_METHOD_NAMES, Request, RequestId, Response,
  },
  mikage_protocol::{
    AgentEvent, ApprovalOption, ApprovalOptionKind, HarnessName, StopReason,
    ToolCallStatus,
  },
  mikage_provider::{Capabilities, Capability},
  serde::{Deserialize, Serialize, de::DeserializeOwned},
  serde_json::Value,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::HashMap,
    io,
    pin::Pin,
    process::Stdio,
    sync::{
      Arc, Mutex,
      atomic::{AtomicI64, Ordering},
    },
  },
  tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader},
    process::{Child, Command},
    sync::{mpsc, oneshot},
  },
};

pub use {
  self::{
    agent::Agent, client::Client, connection::Connection, error::Error,
    harness::Harness, inbox::Inbox, incoming::Incoming, method::Method,
    normalize::Normalize, notification::Notification, permission::Permission,
  },
  agent_client_protocol_schema::{ProtocolVersion, v1},
};

mod agent;
mod client;
mod connection;
mod envelope;
mod error;
mod harness;
mod inbox;
mod incoming;
mod method;
mod normalize;
mod notification;
mod pending;
mod permission;
mod writer;

type Result<T = (), E = Error> = std::result::Result<T, E>;

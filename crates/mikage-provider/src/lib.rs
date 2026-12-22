use {
  base64::{Engine, prelude::BASE64_STANDARD},
  camino::Utf8PathBuf,
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalOption, ApprovalResponse, Attachment,
    Capabilities, ConfigOption, Cost, ErrorChain, Exposure, HarnessName, Job,
    Probe, Quota, RunId, SlashCommand, StopReason, Support, ToolDetail, Usage,
  },
  serde::Deserialize,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    cmp::Ordering,
    collections::{BTreeMap, HashMap, HashSet},
    fs::{self, File},
    io::{self, Read, Seek},
    mem,
    pin::Pin,
    process::{Output, Stdio},
    str::FromStr,
    sync::{Arc, Mutex, PoisonError, RwLock},
    time::Duration,
  },
  tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::{mpsc, oneshot},
    task::JoinHandle,
  },
};

use self::{process_group::ProcessGroup, waiting::Waiting};

#[cfg(feature = "conformance")]
pub use self::{conformance::conformance, exchange::Exchange};

pub use self::{
  ask::Ask, command_line::command_line, content::Content, controls::Controls,
  driver::Driver, driver_kind::DriverKind, error::Error,
  generation::Generation, harness::Harness, instructions::Instructions,
  mcp::Mcp, open_session::OpenSession, opened::Opened, pending::Pending,
  process::Process, provider_event::ProviderEvent, requests::Requests,
  resume::Resume, session::Session, spawn_ext::SpawnExt,
  text_command::TextCommand, turn::Turn, turn_input::TurnInput,
  turn_outcome::TurnOutcome, turns::Turns, version::Version,
  version_error::VersionError, version_range::VersionRange, versions::Versions,
  worker::Worker,
};

mod ask;
mod command_line;
#[cfg(feature = "conformance")]
mod conformance;
mod content;
mod controls;
mod driver;
mod driver_kind;
pub mod error;
#[cfg(feature = "conformance")]
mod exchange;
mod generation;
mod harness;
mod instructions;
mod mcp;
mod open_session;
mod opened;
mod pending;
mod process;
mod process_group;
mod provider_event;
mod requests;
mod resume;
mod session;
mod spawn_ext;
mod text_command;
mod turn;
mod turn_input;
mod turn_outcome;
mod turns;
mod version;
mod version_error;
mod version_range;
mod versions;
mod waiting;
mod worker;

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;

use {
  base64::{Engine, prelude::BASE64_STANDARD},
  camino::Utf8PathBuf,
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalOption, ApprovalResponse, Attachment,
    Capabilities, ConfigOption, Exposure, HarnessName, Probe, RunId,
    SlashCommand, StopReason, Support, ToolDetail,
  },
  serde::Deserialize,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    cmp::Ordering,
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    fs, io,
    os::unix::process::CommandExt,
    pin::Pin,
    process::{Child, Command, Output, Stdio},
    str::FromStr,
    sync::{Mutex, PoisonError, RwLock},
    time::Duration,
  },
  tokio::{
    sync::{mpsc, oneshot},
    task::JoinHandle,
  },
};

#[cfg(feature = "conformance")]
pub use self::conformance::conformance;

pub use self::{
  command_line::command_line, content::Content, controls::Controls,
  driver::Driver, driver_kind::DriverKind, error::Error,
  error_chain::ErrorChain, generation::Generation, harness::Harness,
  instructions::Instructions, mcp::Mcp, open_session::OpenSession,
  opened::Opened, process_group::ProcessGroup, provider_event::ProviderEvent,
  session::Session, spawn_ext::SpawnExt, text_command::TextCommand,
  turn_input::TurnInput, turn_outcome::TurnOutcome, version::Version,
  version_error::VersionError, version_range::VersionRange, versions::Versions,
  worker::Worker,
};

mod command_line;
#[cfg(feature = "conformance")]
mod conformance;
mod content;
mod controls;
mod driver;
mod driver_kind;
pub mod error;
mod error_chain;
mod generation;
mod harness;
mod instructions;
mod mcp;
mod open_session;
mod opened;
mod process_group;
mod provider_event;
mod session;
mod spawn_ext;
mod text_command;
mod turn_input;
mod turn_outcome;
mod version;
mod version_error;
mod version_range;
mod versions;
mod worker;

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;

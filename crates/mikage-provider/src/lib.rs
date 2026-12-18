use {
  camino::Utf8PathBuf,
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalOption, ApprovalResponse, ConfigOption,
    HarnessName, Probe, RunId, StopReason,
  },
  snafu::Snafu,
  std::{
    backtrace::Backtrace,
    collections::{BTreeMap, BTreeSet},
    pin::Pin,
  },
  tokio::sync::mpsc,
};

#[cfg(feature = "conformance")]
pub use self::conformance::conformance;

pub use self::{
  capabilities::Capabilities, capability::Capability, driver::Driver,
  error::Error, harness::Harness, mcp::Mcp, open_session::OpenSession,
  opened::Opened, provider_event::ProviderEvent, session::Session,
  turn_input::TurnInput, turn_outcome::TurnOutcome,
};

mod capabilities;
mod capability;
#[cfg(feature = "conformance")]
mod conformance;
mod driver;
pub mod error;
mod harness;
mod mcp;
mod open_session;
mod opened;
mod provider_event;
mod session;
mod turn_input;
mod turn_outcome;

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;

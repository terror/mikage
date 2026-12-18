use {
  camino::Utf8PathBuf,
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalOption, ApprovalResponse, ConfigOption,
    Exposure, HarnessName, Probe, RunId, SlashCommand, StopReason,
  },
  serde::Deserialize,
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
  driver_kind::DriverKind, error::Error, harness::Harness,
  instructions::Instructions, mcp::Mcp, open_session::OpenSession,
  opened::Opened, provider_event::ProviderEvent, session::Session,
  turn_input::TurnInput, turn_outcome::TurnOutcome,
};

mod capabilities;
mod capability;
#[cfg(feature = "conformance")]
mod conformance;
mod driver;
mod driver_kind;
pub mod error;
mod harness;
mod instructions;
mod mcp;
mod open_session;
mod opened;
mod provider_event;
mod session;
mod turn_input;
mod turn_outcome;

pub fn chain(error: &dyn std::error::Error) -> String {
  std::iter::successors(Some(error), |error| error.source())
    .map(ToString::to_string)
    .collect::<Vec<String>>()
    .join(": ")
}

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;

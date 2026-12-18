use {
  mikage_acp::{Agent, ProtocolVersion, v1},
  mikage_core::HarnessName,
  snafu::{Snafu, ensure},
  std::{backtrace::Backtrace, collections::BTreeSet, process::Stdio},
};

pub use self::{
  capabilities::Capabilities, capability::Capability, connection::Connection,
  error::Error, harness::Harness,
};

mod capabilities;
mod capability;
mod connection;
mod error;
mod harness;

type Result<T = (), E = Error> = std::result::Result<T, E>;

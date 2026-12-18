use {
  camino::Utf8Path,
  mikage_protocol::{Event, Record, State, StateError, Timestamp},
  rusqlite::Connection,
  snafu::{ResultExt, Snafu, ensure},
  std::backtrace::Backtrace,
};

pub use self::{error::Error, store::Store};

mod error;
mod store;

type Result<T = (), E = Error> = std::result::Result<T, E>;

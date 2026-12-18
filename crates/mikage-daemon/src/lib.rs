use {
  self::live::Live,
  camino::{Utf8Path, Utf8PathBuf},
  mikage_acp::{Agent, Client, Incoming, Permission, v1},
  mikage_core::{
    ApprovalId, Decision, Event, HarnessName, SessionId, State, Task, TaskId,
  },
  mikage_git::Repository,
  mikage_harness::Harness,
  mikage_store::Store,
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    collections::HashMap,
    io,
    sync::{Arc, Mutex},
  },
  tokio::{
    sync::{oneshot, watch},
    task::JoinHandle,
  },
};

pub use self::{daemon::Daemon, error::Error};

mod daemon;
mod error;
mod live;

type Result<T = (), E = Error> = std::result::Result<T, E>;

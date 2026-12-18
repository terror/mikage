use {
  self::{
    channels::Channels, effect::Effect, live::Live, prompt::Prompt,
    repository::Repository,
  },
  camino::{Utf8Path, Utf8PathBuf},
  mikage_protocol::{
    ApprovalId, ApprovalResponse, Command, CommandId, Event, HarnessName,
    Project, ProjectId, Record, Response, RunId, RunState, SessionId,
    SessionState, State, StateError, Thread, ThreadId, Timestamp, Transcript,
    Update, WorktreeState,
  },
  mikage_provider_acp::{Agent, Harness, Incoming, Normalize, Permission, v1},
  mikage_storage::{Claim, Commit, Enqueue, Receipt, Settle, Store},
  serde::{Deserialize, Serialize},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::HashMap,
    fs::File,
    io,
    pin::Pin,
    string::FromUtf8Error,
    sync::{Arc, Mutex},
    time::Duration,
  },
  tokio::{
    sync::{Notify, broadcast, mpsc, oneshot, watch},
    task::JoinHandle,
  },
};

#[cfg(any(test, feature = "fixture"))]
pub use self::fixture::Fixture;

pub use self::{error::Error, orchestrator::Orchestrator, worktree::Worktree};

mod channels;
mod effect;
mod error;
#[cfg(any(test, feature = "fixture"))]
mod fixture;
mod live;
mod orchestrator;
mod prompt;
mod repository;
mod worktree;

type Result<T = (), E = Error> = std::result::Result<T, E>;

type PromptFuture = Pin<
  Box<
    dyn Future<Output = Result<v1::PromptResponse, mikage_provider_acp::Error>>
      + Send,
  >,
>;

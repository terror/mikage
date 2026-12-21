use {
  camino::{Utf8Path, Utf8PathBuf},
  futures_util::{SinkExt, StreamExt},
  mikage_protocol::{
    ApprovalId, ApprovalResponse, Attachment, AutomationId, AutomationSpec,
    Change, CleanupId, ClientMessage, Command, CommandId, DiffOptions,
    FileDiff, HEARTBEAT, HarnessInfo, HarnessName, Hello, Notification,
    ProjectId, PromptTextError, Response, RunId, ServerMessage, SessionId,
    Skew, ThreadId, Timestamp,
  },
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    cmp,
    collections::HashMap,
    env, io,
    net::{AddrParseError, SocketAddr},
    path::Path,
    sync::{
      Arc, Mutex,
      atomic::{AtomicU64, Ordering},
    },
    time::{Duration, UNIX_EPOCH},
  },
  tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{
      mpsc::{self, error::TryRecvError},
      oneshot,
    },
  },
  tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{
      self, Message,
      client::IntoClientRequest,
      http::{header, header::InvalidHeaderValue},
    },
  },
};

pub use self::{
  address::address, client::Client, data_dir::data_dir, error::Error,
  feed::Feed, fingerprint::fingerprint, subscription::Subscription,
  token::token,
};

use self::{pending::Pending, status::Status};

macro_rules! pick {
  ($pattern:pat => $value:expr) => {
    |response| match response {
      $pattern => Ok($value),
      response => Err(response),
    }
  };
}

mod address;
mod client;
mod data_dir;
mod error;
#[cfg(test)]
mod fake_server;
mod feed;
mod fingerprint;
mod pending;
mod status;
mod subscription;
mod token;

type Result<T = (), E = Error> = std::result::Result<T, E>;

pub const ADDRESS: &str = "127.0.0.1:7271";

pub const ADDRESS_ENV: &str = "MIKAGE_ADDRESS";

pub const DATA_ENV: &str = "MIKAGE_DATA";

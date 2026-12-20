use {
  camino::Utf8Path,
  futures_util::{SinkExt, StreamExt},
  mikage_protocol::{
    ApprovalId, ApprovalResponse, Attachment, AutomationId, AutomationSpec,
    Change, ClientMessage, Command, CommandId, DiffOptions, FileDiff,
    HEARTBEAT, HarnessInfo, HarnessName, Hello, Notification, ProjectId,
    PromptTextError, Response, RunId, ServerMessage, SessionId, Skew, ThreadId,
    Timestamp,
  },
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    cmp,
    collections::HashMap,
    io,
    net::SocketAddr,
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
  client::Client, error::Error, feed::Feed, fingerprint::fingerprint,
  subscription::Subscription,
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

mod client;
mod error;
#[cfg(test)]
mod fake_server;
mod feed;
mod fingerprint;
mod pending;
mod status;
mod subscription;

type Result<T = (), E = Error> = std::result::Result<T, E>;

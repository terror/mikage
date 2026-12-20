use {
  camino::Utf8Path,
  futures_util::{SinkExt, StreamExt},
  mikage_protocol::{
    ApprovalId, ApprovalResponse, Attachment, AutomationId, AutomationSpec,
    ClientMessage, Command, CommandId, DiffOptions, FileDiff, HEARTBEAT,
    HarnessInfo, HarnessName, Hello, Notification, ProjectId, PromptTextError,
    Response, RunId, ServerMessage, SessionId, Setting, Skew, ThreadId,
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

use self::status::Status;

mod client;
mod error;
mod feed;
mod fingerprint;
mod status;
mod subscription;

type Result<T = (), E = Error> = std::result::Result<T, E>;

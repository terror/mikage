use {
  camino::Utf8Path,
  futures_util::{SinkExt, StreamExt},
  mikage_protocol::{
    ApprovalId, ApprovalResponse, BUILD, ClientMessage, Command, CommandId,
    FileDiff, HarnessName, PID, ProjectId, Record, Response, RunId,
    ServerMessage, SessionId, Tail, ThreadId, Update,
  },
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    collections::HashMap,
    io,
    net::SocketAddr,
    path::Path,
    sync::{
      Arc, Mutex,
      atomic::{AtomicU64, Ordering},
    },
    time::UNIX_EPOCH,
  },
  tokio::{
    net::TcpStream,
    sync::{mpsc, oneshot},
  },
  tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{
      self, Message,
      client::IntoClientRequest,
      http::{header, header::InvalidHeaderValue},
    },
  },
};

pub use self::{
  client::Client, error::Error, fingerprint::fingerprint,
  notification::Notification,
};

mod client;
mod error;
mod fingerprint;
mod notification;

type Result<T = (), E = Error> = std::result::Result<T, E>;

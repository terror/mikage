use {
  camino::Utf8Path,
  futures_util::{SinkExt, StreamExt},
  mikage_protocol::{
    ApprovalId, ApprovalResponse, BUILD, ClientMessage, Command, CommandId,
    FileDiff, HarnessName, Notification, PID, ProjectId, Response, RunId,
    ServerMessage, SessionId, ThreadId,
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

pub use self::{client::Client, error::Error, fingerprint::fingerprint};

mod client;
mod error;
mod fingerprint;

type Result<T = (), E = Error> = std::result::Result<T, E>;

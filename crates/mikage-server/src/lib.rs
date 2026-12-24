use {
  self::peer::Peer,
  camino::{Utf8Path, Utf8PathBuf},
  futures_util::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
  },
  mikage_orchestration::{Failure, Notice, Orchestrator, Subscription},
  mikage_protocol::{
    ClientMessage, ErrorChain, Hello, Loopback, Response, ServerMessage,
    TOKEN_FILE,
  },
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    fmt::{self, Display, Formatter},
    io::{self, Write},
    net::SocketAddr,
    os::unix::fs::OpenOptionsExt,
    sync::Arc,
    time::Duration,
  },
  tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpListener,
    sync::{
      mpsc::{self, error::TrySendError},
      watch,
    },
    task::{JoinHandle, JoinSet},
  },
  tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{
      self, Bytes, Message,
      http::{StatusCode, header},
    },
  },
  uuid::Uuid,
};

pub use self::{error::Error, server::Server, token::Token};

mod error;
mod peer;
mod server;
mod token;

type Result<T = (), E = Error> = std::result::Result<T, E>;

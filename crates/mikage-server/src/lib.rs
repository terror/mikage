use {
  self::{outgoing::Outgoing, peer::Peer},
  camino::{Utf8Path, Utf8PathBuf},
  futures_util::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
  },
  mikage_orchestration::{Notice, Orchestrator, Subscription},
  mikage_protocol::{
    BUILD, ClientMessage, Command, CommandId, PID, Response, ServerMessage,
  },
  snafu::{ResultExt, Snafu},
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
    net::{TcpListener, TcpStream},
    sync::{Notify, mpsc},
    task::JoinSet,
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
mod outgoing;
mod peer;
mod server;
mod token;

type Result<T = (), E = Error> = std::result::Result<T, E>;

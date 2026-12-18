use {
  self::{
    channels::Channels, live::Live, outgoing::Outgoing, peer::Peer,
    prompt::Prompt, repository::Repository, store::Store,
  },
  camino::{Utf8Path, Utf8PathBuf},
  futures_util::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
  },
  mikage_protocol::{
    AgentEvent, ApprovalId, ApprovalResponse, ClientMessage, Command, Event,
    HarnessName, Project, ProjectId, Record, Response, RunId, RunState,
    ServerMessage, SessionId, SessionState, State, StateError, Thread,
    ThreadId, Update,
  },
  mikage_provider_acp::{Agent, Harness, Incoming, Normalize, Permission, v1},
  rusqlite::Connection,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    collections::HashMap,
    fmt::{self, Display, Formatter},
    fs::File,
    io::{self, Write},
    net::SocketAddr,
    os::unix::fs::OpenOptionsExt,
    pin::Pin,
    string::FromUtf8Error,
    sync::{Arc, Mutex},
  },
  tokio::{
    net::{TcpListener, TcpStream},
    sync::{broadcast, mpsc, oneshot, watch},
    task::{JoinHandle, JoinSet},
  },
  tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{
      self, Message,
      http::{StatusCode, header},
    },
  },
  uuid::Uuid,
};

pub use self::{
  daemon::Daemon, error::Error, server::Server, token::Token,
  worktree::Worktree,
};

#[cfg(test)]
use self::fixture::Fixture;

mod channels;
mod daemon;
mod error;
#[cfg(test)]
mod fixture;
mod live;
mod outgoing;
mod peer;
mod prompt;
mod repository;
mod server;
mod store;
mod token;
mod worktree;

type Result<T = (), E = Error> = std::result::Result<T, E>;

type PromptFuture = Pin<
  Box<
    dyn Future<Output = Result<v1::PromptResponse, mikage_provider_acp::Error>>
      + Send,
  >,
>;

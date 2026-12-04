use {
  command::Command,
  connection::Connection,
  cursor::Cursor,
  mikage_protocol::{
    ClientMessage, FrameReader, FrameWriter, Hello, PaneId, ServerMessage,
    Size, WindowId,
  },
  mikage_tmux::{Client, Layout, Notification, Update},
  pane::Pane,
  ring::Ring,
  snafu::{OptionExt, Snafu, ensure},
  state::State,
  std::{
    backtrace::Backtrace,
    collections::{BTreeMap, HashMap, VecDeque},
    hash::{BuildHasher, RandomState},
    sync::{
      Arc,
      atomic::{AtomicU64, Ordering},
    },
  },
  step::Step,
  tokio::{
    io::{AsyncRead, AsyncWrite, split},
    sync::{Mutex, Notify, mpsc, watch},
  },
};

#[cfg(test)]
use {
  hegel::{TestCase, generators},
  mikage_client::Viewer,
  mikage_test::{TestServer, within},
  std::num::NonZeroU16,
  tokio::io::{DuplexStream, ReadHalf, WriteHalf, duplex},
};

pub use {daemon::Daemon, error::Error};

mod command;
mod connection;
mod cursor;
mod daemon;
mod error;
mod pane;
mod ring;
mod state;
mod step;

const CHUNK: usize = 1 << 16;

const COMMAND_QUEUE: usize = 1 << 6;

const INPUT_CHUNK: usize = 1 << 10;

const RING_CAPACITY: usize = 1 << 20;

type Result<T = (), E = Error> = std::result::Result<T, E>;

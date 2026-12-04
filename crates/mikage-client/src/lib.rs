use {
  mikage_protocol::{
    ClientMessage, FrameReader, FrameWriter, Hello, PaneId, ServerMessage,
  },
  snafu::{Snafu, ensure},
  std::{backtrace::Backtrace, collections::BTreeMap},
  tokio::io::{AsyncRead, AsyncWrite, ReadHalf, WriteHalf, split},
};

#[cfg(test)]
use {
  mikage_protocol::Size,
  mikage_test::within,
  tokio::io::{DuplexStream, duplex},
};

pub use {error::Error, viewer::Viewer};

mod error;
mod viewer;

type Result<T = (), E = Error> = std::result::Result<T, E>;

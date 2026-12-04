use {
  serde::{Deserialize, Serialize, de::DeserializeOwned},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    fmt::{self, Display, Formatter},
    io,
  },
  tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
};

#[cfg(test)]
use {
  hegel::{DefaultGenerator, TestCase, generators},
  mikage_test::within,
  serde::{Serializer, ser},
  std::time::Duration,
  tokio::{
    io::{duplex, split},
    time::timeout,
  },
};

pub use {
  client_message::ClientMessage, error::Error, frame_reader::FrameReader,
  frame_writer::FrameWriter, hello::Hello, pane_id::PaneId,
  server_message::ServerMessage, size::Size, window_id::WindowId,
};

mod client_message;
mod error;
mod frame_reader;
mod frame_writer;
mod hello;
mod pane_id;
mod server_message;
mod size;
mod window_id;

const FRAME_LIMIT: usize = 1 << 24;

const MAGIC: [u8; 6] = *b"mikage";

const VERSION: u32 = 1;

type Result<T = (), E = Error> = std::result::Result<T, E>;

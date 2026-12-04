use {
  batch::Batch,
  fields::Fields,
  reader::Reader,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    backtrace::Backtrace,
    ffi::OsStr,
    fmt::{self, Display, Formatter},
    io,
    path::Path,
    process::Stdio,
    str::{self, FromStr},
    time::Duration,
  },
  tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::{Mutex, mpsc, oneshot},
  },
};

#[cfg(test)]
use {
  indoc::indoc,
  std::{num::NonZeroU16, path::PathBuf, process},
  tempfile::TempDir,
  test_server::TestServer,
  tokio::time::{sleep, timeout},
};

pub use {
  block::Block, client::Client, error::Error, event::Event,
  notification::Notification, pane_id::PaneId, parser::Parser,
  session_id::SessionId, snapshot::Snapshot, update::Update,
  window_id::WindowId,
};

mod batch;
mod block;
mod client;
mod error;
mod event;
mod fields;
mod notification;
mod pane_id;
mod parser;
mod reader;
mod session_id;
mod snapshot;
#[cfg(test)]
mod test_server;
mod update;
mod window_id;

type Output = Vec<Vec<u8>>;

type Reply = Result<Vec<Output>>;

type Result<T = (), E = Error> = std::result::Result<T, E>;

fn unescape(value: &[u8]) -> Option<Vec<u8>> {
  let mut data = Vec::with_capacity(value.len());

  let mut bytes = value.iter().copied();

  while let Some(byte) = bytes.next() {
    if byte != b'\\' {
      data.push(byte);
      continue;
    }

    let mut code = 0u16;

    for _ in 0..3 {
      let digit = bytes.next().filter(|digit| (b'0'..=b'7').contains(digit))?;
      code = code * 8 + u16::from(digit - b'0');
    }

    data.push(u8::try_from(code).ok()?);
  }

  Some(data)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn identifiers() {
    assert_eq!(PaneId(1).to_string(), "%1");
    assert_eq!(SessionId(2).to_string(), "$2");
    assert_eq!(WindowId(3).to_string(), "@3");
  }

  #[test]
  fn unescaping() {
    #[track_caller]
    fn case(value: &[u8], expected: Option<&[u8]>) {
      assert_eq!(unescape(value).as_deref(), expected);
    }

    case(b"", Some(b""));
    case(b"foo", Some(b"foo"));
    case(b"foo\\033\\134bar\\377", Some(b"foo\x1b\\bar\xff"));
    case(b"\\", None);
    case(b"\\03", None);
    case(b"\\038", None);
    case(b"\\400", None);
  }
}

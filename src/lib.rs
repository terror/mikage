use {
  attribute::Attribute,
  batch::Batch,
  connection::Connection,
  cursor::Cursor,
  fields::Fields,
  pane::Pane,
  reader::Reader,
  ring::Ring,
  serde::{Deserialize, Serialize, de::DeserializeOwned},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  state::State,
  std::{
    backtrace::Backtrace,
    collections::{BTreeMap, HashMap, VecDeque},
    ffi::OsStr,
    fmt::{self, Display, Formatter},
    hash::{BuildHasher, RandomState},
    io,
    path::Path,
    process::Stdio,
    str::{self, FromStr},
    sync::{
      Arc,
      atomic::{AtomicU64, Ordering},
    },
    time::Duration,
  },
  step::Step,
  style::Style,
  styles::Styles,
  tokio::{
    io::{
      AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt,
      BufReader, ReadHalf, WriteHalf, split,
    },
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::{Mutex, Notify, mpsc, oneshot, watch},
  },
  tracker::Tracker,
  unicode_width::UnicodeWidthChar,
  vte::{Params, Perform},
};

#[cfg(test)]
use {
  hegel::{DefaultGenerator, Generator, TestCase, generators},
  indoc::indoc,
  serde::{Serializer, ser},
  std::{num::NonZeroU16, path::PathBuf, process, thread},
  tempfile::TempDir,
  test_server::TestServer,
  tokio::{
    io::{DuplexStream, duplex},
    runtime::{self, Runtime},
    time::{sleep, timeout},
  },
};

pub use {
  block::Block, client::Client, client_message::ClientMessage, daemon::Daemon,
  error::Error, event::Event, frame_reader::FrameReader,
  frame_writer::FrameWriter, hello::Hello, notification::Notification,
  pane_id::PaneId, parser::Parser, server_message::ServerMessage,
  session_id::SessionId, size::Size, snapshot::Snapshot, update::Update,
  viewer::Viewer, window_id::WindowId,
};

mod attribute;
mod batch;
mod block;
mod client;
mod client_message;
mod connection;
mod cursor;
mod daemon;
mod error;
mod event;
mod fields;
mod frame_reader;
mod frame_writer;
mod hello;
mod notification;
mod pane;
mod pane_id;
mod parser;
mod reader;
mod ring;
mod server_message;
mod session_id;
mod size;
mod snapshot;
mod state;
mod step;
mod style;
mod styles;
#[cfg(test)]
mod test_server;
mod tracker;
mod update;
mod viewer;
mod window_id;

const CHUNK: usize = 1 << 16;

const FRAME_LIMIT: usize = 1 << 24;

const MAGIC: [u8; 6] = *b"mikage";

const RING_CAPACITY: usize = 1 << 20;

const VERSION: u32 = 1;

type Output = Vec<Vec<u8>>;

type Reply = Result<Vec<Output>>;

type Result<T = (), E = Error> = std::result::Result<T, E>;

#[cfg(test)]
fn escape(tc: &TestCase, data: &[u8]) -> Vec<u8> {
  data
    .iter()
    .flat_map(|&byte| {
      if byte < b' ' || byte == b'\\' || tc.draw_silent(generators::booleans())
      {
        format!("\\{byte:03o}").into_bytes()
      } else {
        vec![byte]
      }
    })
    .collect()
}

#[cfg(test)]
fn malformed_identifier(tc: &TestCase, sigil: u8) -> Vec<u8> {
  if tc.draw_silent(generators::booleans()) {
    let sigil = tc.draw_silent(
      generators::integers::<u8>()
        .filter(move |&byte| byte != sigil && byte != b' '),
    );

    let id = tc.draw_silent(generators::integers::<u32>());

    return [&[sigil], id.to_string().as_bytes()].concat();
  }

  [&[sigil], malformed_integer(tc, u32::MAX.into()).as_slice()].concat()
}

#[cfg(test)]
fn malformed_integer(tc: &TestCase, max: u64) -> Vec<u8> {
  match tc.draw_silent(generators::integers::<u8>().max_value(2)) {
    0 => Vec::new(),
    1 => tc
      .draw_silent(
        generators::integers::<u128>().min_value(u128::from(max) + 1),
      )
      .to_string()
      .into_bytes(),
    _ => {
      let mut digits = tc
        .draw_silent(generators::integers::<u64>().max_value(max))
        .to_string()
        .into_bytes();

      let index =
        tc.draw_silent(generators::integers::<usize>().max_value(digits.len()));

      let byte = tc.draw_silent(
        generators::integers::<u8>()
          .filter(|byte| !byte.is_ascii_digit() && *byte != b' '),
      );

      digits.insert(index, byte);

      digits
    }
  }
}

#[cfg(test)]
async fn within<F: Future>(future: F) -> F::Output {
  timeout(Duration::from_secs(5), future).await.unwrap()
}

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

  #[hegel::test]
  fn overflowing_escapes_are_rejected(tc: TestCase) {
    let prefix = tc.draw(generators::binary());

    let code = tc.draw(
      generators::integers::<u16>()
        .min_value(0o400)
        .max_value(0o777),
    );

    let suffix = tc.draw(generators::binary());

    assert_eq!(
      unescape(
        &[
          escape(&tc, &prefix).as_slice(),
          format!("\\{code:03o}").as_bytes(),
          &suffix,
        ]
        .concat(),
      ),
      None,
    );
  }

  #[hegel::test]
  fn truncated_escapes_are_rejected(tc: TestCase) {
    let prefix = tc.draw(generators::binary());

    let digits = tc.draw(
      generators::vecs(
        generators::integers::<u8>().min_value(b'0').max_value(b'7'),
      )
      .max_size(2),
    );

    let suffix = tc.draw(generators::binary());

    tc.assume(
      !suffix
        .first()
        .is_some_and(|byte| (b'0'..=b'7').contains(byte)),
    );

    assert_eq!(
      unescape(
        &[escape(&tc, &prefix).as_slice(), b"\\", &digits, &suffix].concat(),
      ),
      None,
    );
  }

  #[hegel::test]
  fn unescaping_inverts_escaping(tc: TestCase) {
    let data = tc.draw(generators::binary());

    assert_eq!(unescape(&escape(&tc, &data)), Some(data));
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

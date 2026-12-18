use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("invalid server address"))]
  Address {
    backtrace: Option<Backtrace>,
    source: AddrParseError,
  },
  #[snafu(transparent)]
  Client {
    backtrace: Option<Backtrace>,
    source: mikage_client::Error,
  },
  #[snafu(display("failed to determine data directory"))]
  DataDir { backtrace: Option<Backtrace> },
  #[snafu(display("failed to create data directory `{path}`"))]
  DataDirCreate {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("data directory is not valid UTF-8"))]
  DataDirUtf8 {
    backtrace: Option<Backtrace>,
    source: camino::FromPathBufError,
  },
  #[snafu(display("failed to start async runtime"))]
  Runtime {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(transparent)]
  Server {
    backtrace: Option<Backtrace>,
    source: mikage_server::Error,
  },
}

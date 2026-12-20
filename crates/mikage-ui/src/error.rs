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
  #[snafu(display("failed to determine config directory"))]
  ConfigDir { backtrace: Option<Backtrace> },
  #[snafu(display("config directory is not valid UTF-8"))]
  ConfigDirUtf8 {
    backtrace: Option<Backtrace>,
    source: camino::FromPathBufError,
  },
  #[snafu(display("failed to parse {name} `{path}`"))]
  ConfigParse {
    backtrace: Option<Backtrace>,
    name: &'static str,
    path: Utf8PathBuf,
    source: serde_json::Error,
  },
  #[snafu(display("failed to read {name} `{path}`"))]
  ConfigRead {
    backtrace: Option<Backtrace>,
    name: &'static str,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to serialize {name}"))]
  ConfigSerialize {
    backtrace: Option<Backtrace>,
    name: &'static str,
    source: serde_json::Error,
  },
  #[snafu(display("failed to write {name} `{path}`"))]
  ConfigWrite {
    backtrace: Option<Backtrace>,
    name: &'static str,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to locate the mikage-ui executable"))]
  CurrentExe {
    backtrace: Option<Backtrace>,
    source: io::Error,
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
  #[snafu(display("failed to start a shell in `{cwd}`: no such directory"))]
  PtyDirectory {
    backtrace: Option<Backtrace>,
    cwd: Utf8PathBuf,
  },
  #[snafu(display("failed to open a terminal"))]
  PtyOpen {
    backtrace: Option<Backtrace>,
    source: Box<dyn std::error::Error + Send + Sync>,
  },
  #[snafu(display("failed to read from a terminal"))]
  PtyReader {
    backtrace: Option<Backtrace>,
    source: Box<dyn std::error::Error + Send + Sync>,
  },
  #[snafu(display("failed to start a shell in `{cwd}`"))]
  PtySpawn {
    backtrace: Option<Backtrace>,
    cwd: Utf8PathBuf,
    source: Box<dyn std::error::Error + Send + Sync>,
  },
  #[snafu(display("failed to write to a terminal"))]
  PtyWriter {
    backtrace: Option<Backtrace>,
    source: Box<dyn std::error::Error + Send + Sync>,
  },
  #[snafu(display("failed to start async runtime"))]
  Runtime {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("mikage server stopped: {message}"))]
  ServerExit {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("failed to open server log `{path}`"))]
  ServerLog {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to write server pid `{path}`"))]
  ServerPid {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to start `{}`", program.display()))]
  ServerSpawn {
    backtrace: Option<Backtrace>,
    program: PathBuf,
    source: io::Error,
  },
  #[snafu(display(
    "an older mikage server on `{address}` would not stop; quit it and reopen \
     mikage"
  ))]
  ServerStale {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
  },
  #[snafu(display("mikage server did not start, see `{log}`"))]
  ServerStart {
    backtrace: Option<Backtrace>,
    log: Utf8PathBuf,
  },
  #[snafu(display("failed to read server token `{path}`"))]
  TokenRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
}

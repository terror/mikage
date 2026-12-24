use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(transparent)]
  Attachment {
    backtrace: Option<Backtrace>,
    source: AttachmentError,
  },
  #[snafu(display("failed to open attachments directory `{path}`"))]
  AttachmentsOpen {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to remove unused attachments from `{path}`"))]
  AttachmentsSweep {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(transparent)]
  Client {
    backtrace: Option<Backtrace>,
    source: mikage_client::Error,
  },
  #[snafu(display("unknown command `{command}`"))]
  Command {
    backtrace: Option<Backtrace>,
    command: String,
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
  #[snafu(display("failed to locate the mikage-desktop executable"))]
  CurrentExe {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to create data directory `{path}`"))]
  DataDirCreate {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display(
    "invalid color `{color}`, expected `#rrggbb` or `#rrggbbaa`"
  ))]
  HexColor {
    backtrace: Option<Backtrace>,
    color: String,
  },
  #[snafu(display("update manifest is not valid for `{target}`: {message}"))]
  Manifest {
    backtrace: Option<Backtrace>,
    message: String,
    target: &'static str,
  },
  #[snafu(display("failed to read update manifest `{}`", path.display()))]
  ManifestRead {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to write pasted file to `{path}`"))]
  PasteWrite {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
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
  #[snafu(display("invalid update public key `{key}`"))]
  PublicKey {
    backtrace: Option<Backtrace>,
    key: String,
  },
  #[snafu(display("failed to ask `{url}` for the latest release"))]
  ReleaseRequest {
    backtrace: Option<Backtrace>,
    source: TransportError,
    url: String,
  },
  #[snafu(display("release feed `{url}` answered with status {status}"))]
  ReleaseStatus {
    backtrace: Option<Backtrace>,
    status: u16,
    url: String,
  },
  #[snafu(display("release feed `{url}` names no version"))]
  ReleaseTag {
    backtrace: Option<Backtrace>,
    url: String,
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
  #[snafu(display("`{text}` is not a shortcut like `mod+shift+k`"))]
  Shortcut {
    backtrace: Option<Backtrace>,
    text: String,
  },
  #[snafu(display("failed to parse theme `{path}`: {source}"))]
  ThemeParse {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: serde_json::Error,
  },
  #[snafu(display("theme `{path}` sets an unknown color `{role}`"))]
  ThemeRole {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    role: String,
  },
  #[snafu(display("another theme is already saved at `{path}`"))]
  ThemeTaken {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
}

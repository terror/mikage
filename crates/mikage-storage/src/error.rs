use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("failed to open database at `{path}`"))]
  DatabaseOpen {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
  },
  #[snafu(display(
    "failed to deserialize event {sequence}, written by another version of \
    mikage: remove the database to start over"
  ))]
  EventDeserialize {
    backtrace: Option<Backtrace>,
    sequence: u64,
    source: serde_json::Error,
  },
  #[snafu(display("failed to insert event into `{path}`"))]
  EventInsert {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to query events in `{path}`"))]
  EventQuery {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to replay event {sequence}"))]
  EventReplay {
    backtrace: Option<Backtrace>,
    sequence: u64,
    source: StateError,
  },
  #[snafu(display("failed to lock `{path}`"))]
  Lock {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: std::io::Error,
  },
  #[snafu(display("another mikage server is using `{path}`"))]
  Locked {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "failed to migrate `{path}` from schema version `{version}`"
  ))]
  Migrate {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
    version: i64,
  },
  #[snafu(display("failed to back up database to `{path}` before migrating"))]
  MigrateBackup {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
  },
  #[snafu(display(
    "failed to deserialize row {rowid} of `{table}` while migrating"
  ))]
  MigrateDeserialize {
    backtrace: Option<Backtrace>,
    rowid: i64,
    source: serde_json::Error,
    table: &'static str,
  },
  #[snafu(display("failed to update effect outbox in `{path}`"))]
  Outbox {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to access receipt for command `{command}`"))]
  Receipt {
    backtrace: Option<Backtrace>,
    command: CommandId,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to create database schema in `{path}`"))]
  SchemaCreate {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
  },
  #[snafu(display(
    "database `{path}` has schema version `{actual}`, but this mikage reads \
    `{oldest}` to `{expected}`: remove it to start over"
  ))]
  SchemaVersionMismatch {
    actual: i64,
    backtrace: Option<Backtrace>,
    expected: i64,
    oldest: i64,
    path: Utf8PathBuf,
  },
  #[snafu(display("failed to query schema version of `{path}`"))]
  SchemaVersionQuery {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
  },
  #[snafu(transparent)]
  State {
    backtrace: Option<Backtrace>,
    source: StateError,
  },
  #[snafu(display("failed to commit transaction to `{path}`"))]
  Transaction {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: rusqlite::Error,
  },
}

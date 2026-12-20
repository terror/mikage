use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("failed to open database at `{path}`"))]
  DatabaseOpen {
    backtrace: Option<Backtrace>,
    path: camino::Utf8PathBuf,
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
  #[snafu(display("failed to insert event"))]
  EventInsert {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to query events"))]
  EventQuery {
    backtrace: Option<Backtrace>,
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
    path: camino::Utf8PathBuf,
    source: std::io::Error,
  },
  #[snafu(display("another mikage server is using `{path}`"))]
  Locked {
    backtrace: Option<Backtrace>,
    path: camino::Utf8PathBuf,
  },
  #[snafu(display("failed to migrate database"))]
  Migrate {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to back up database to `{path}` before migrating"))]
  MigrateBackup {
    backtrace: Option<Backtrace>,
    path: camino::Utf8PathBuf,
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
  #[snafu(display("failed to update effect outbox"))]
  Outbox {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to access command receipts"))]
  Receipt {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(display("failed to create database schema"))]
  SchemaCreate {
    backtrace: Option<Backtrace>,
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
    path: camino::Utf8PathBuf,
  },
  #[snafu(display("failed to query database schema version"))]
  SchemaVersionQuery {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
  #[snafu(transparent)]
  State {
    backtrace: Option<Backtrace>,
    source: StateError,
  },
  #[snafu(display("failed to commit transaction"))]
  Transaction {
    backtrace: Option<Backtrace>,
    source: rusqlite::Error,
  },
}

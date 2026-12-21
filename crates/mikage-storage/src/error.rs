use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("failed to open `{path}`"))]
  BackendOpen {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(context(false), display("failed to commit to the database"))]
  Commit {
    backtrace: Option<Backtrace>,
    source: redb::CommitError,
  },
  #[snafu(display("failed to open database at `{path}`"))]
  DatabaseOpen {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: DatabaseError,
  },
  #[snafu(display("command `{command}` has already run"))]
  Duplicate {
    backtrace: Option<Backtrace>,
    command: CommandId,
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
  #[snafu(display("failed to replay event {sequence}"))]
  EventReplay {
    backtrace: Option<Backtrace>,
    sequence: u64,
    source: StateError,
  },
  #[snafu(display("another mikage server is using `{path}`"))]
  Locked {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "failed to deserialize entry {key} of `{table}` while migrating"
  ))]
  MigrateDeserialize {
    backtrace: Option<Backtrace>,
    key: u64,
    source: serde_json::Error,
    table: String,
  },
  #[snafu(display(
    "database `{path}` has schema version `{actual}`, but this mikage reads \
    up to `{expected}`: upgrade mikage"
  ))]
  SchemaVersionMismatch {
    actual: u64,
    backtrace: Option<Backtrace>,
    expected: u64,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "database `{path}` has no schema version: remove it to start over"
  ))]
  SchemaVersionMissing {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(transparent)]
  State {
    backtrace: Option<Backtrace>,
    source: StateError,
  },
  #[snafu(context(false), display("failed to access the database"))]
  Storage {
    backtrace: Option<Backtrace>,
    source: StorageError,
  },
  #[snafu(context(false), display("failed to open a database table"))]
  Table {
    backtrace: Option<Backtrace>,
    source: redb::TableError,
  },
  #[snafu(context(false), display("failed to begin a database transaction"))]
  Transaction {
    backtrace: Option<Backtrace>,
    source: redb::TransactionError,
  },
}

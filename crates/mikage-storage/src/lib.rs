use {
  self::{
    backend::Backend, migration::Migration, outbox_entry::OutboxEntry,
    outbox_status::OutboxStatus, statistic::Statistic,
  },
  camino::{Utf8Path, Utf8PathBuf},
  mikage_protocol::{
    CloneUrl, CommandId, Event, Record, Response, State, StateError, ThreadId,
    Timestamp,
  },
  redb::{
    BackendError, Database, DatabaseError, ReadableDatabase, ReadableTable,
    StorageBackend, StorageError, TableDefinition, TableHandle, TypeName,
    WriteTransaction, backends::FileBackend,
  },
  serde::{Deserialize, Serialize},
  serde_json::Value,
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{backtrace::Backtrace, collections::HashSet, fs::File, io, ops::Bound},
};

pub use self::{
  claim::Claim, commit::Commit, effect_id::EffectId, enqueue::Enqueue,
  error::Error, receipt::Receipt, settle::Settle, store::Store,
};

macro_rules! define_table {
  ($name:ident, $key:ty, $value:ty) => {
    const $name: TableDefinition<$key, $value> =
      TableDefinition::new(stringify!($name));
  };
}

mod backend;
mod claim;
mod commit;
mod effect_id;
mod enqueue;
mod error;
mod migration;
mod migrations;
mod outbox_entry;
mod outbox_status;
mod receipt;
mod settle;
mod statistic;
mod store;

define_table! { COMMAND_ID_TO_RESPONSE, &str, &str }
define_table! { EFFECT_ID_TO_OUTBOX_ENTRY, u64, OutboxEntry }
define_table! { EFFECT_ID_TO_SETTLED_ENTRY, u64, OutboxEntry }
define_table! { SEQUENCE_NUMBER_TO_EVENT, u64, (i64, &str) }
define_table! { STATISTIC_TO_VALUE, u64, u64 }

type Result<T = (), E = Error> = std::result::Result<T, E>;

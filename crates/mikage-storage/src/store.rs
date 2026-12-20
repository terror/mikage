use super::*;

pub struct Store {
  _lock: File,
  connection: Connection,
  path: Utf8PathBuf,
  state: State,
}

impl Store {
  const LANE: &str = "default";

  const SCHEMA: &str = "
    CREATE TABLE events (
      sequence INTEGER PRIMARY KEY AUTOINCREMENT,
      event TEXT NOT NULL,
      at INTEGER,
      command_id TEXT,
      thread_id TEXT
    ) STRICT;

    CREATE TABLE receipts (
      command_id TEXT PRIMARY KEY,
      thread_id TEXT,
      sequence INTEGER NOT NULL,
      status TEXT NOT NULL,
      response TEXT,
      error TEXT,
      accepted_at INTEGER NOT NULL
    ) STRICT;

    CREATE TABLE outbox (
      id TEXT PRIMARY KEY,
      command_id TEXT NOT NULL,
      thread_id TEXT,
      lane TEXT NOT NULL,
      effect TEXT NOT NULL,
      status TEXT NOT NULL,
      attempts INTEGER NOT NULL DEFAULT 0,
      available_at INTEGER NOT NULL,
      last_error TEXT,
      created_at INTEGER NOT NULL,
      updated_at INTEGER NOT NULL
    ) STRICT;

    CREATE INDEX outbox_claim ON outbox (status, available_at);

    CREATE INDEX outbox_thread ON outbox (thread_id, status);

    CREATE TABLE metadata (
      key TEXT PRIMARY KEY,
      value TEXT NOT NULL
    ) STRICT;

    INSERT INTO metadata (key, value)
      VALUES ('epoch', lower(hex(randomblob(16))));
  ";

  pub fn append(&mut self, at: Timestamp, event: Event) -> Result<Record> {
    Ok(self.commit(at, Commit::new().event(event))?.remove(0))
  }

  pub fn attempts(&self, command: CommandId) -> Result<Vec<u32>> {
    self
      .connection
      .prepare(
        "SELECT attempts FROM outbox WHERE command_id = ?1 ORDER BY rowid",
      )
      .and_then(|mut statement| {
        statement
          .query_map([command.to_string()], |row| row.get(0))?
          .collect::<rusqlite::Result<Vec<u32>>>()
      })
      .context(error::Outbox { path: &self.path })
  }

  #[must_use]
  pub fn backup_path(path: &Utf8Path, version: i64) -> Utf8PathBuf {
    format!("{path}.v{version}").into()
  }

  pub fn claim(&mut self, now: Timestamp) -> Result<Option<Claim>> {
    self
      .connection
      .query_row(
        "
          UPDATE outbox SET status = ?3, updated_at = ?1
          WHERE id = (
            SELECT id FROM outbox AS head
            WHERE status = ?2
              AND available_at <= ?1
              AND NOT EXISTS (
                SELECT 1 FROM outbox AS earlier
                WHERE earlier.thread_id IS head.thread_id
                  AND earlier.status IN (?2, ?3)
                  AND earlier.rowid < head.rowid
              )
            ORDER BY rowid
            LIMIT 1
          )
          RETURNING id, effect, attempts
        ",
        (i64::from(now), OutboxStatus::Pending, OutboxStatus::Running),
        |row| {
          Ok(Claim {
            attempts: row.get(2)?,
            effect: row.get(1)?,
            id: row.get(0)?,
          })
        },
      )
      .optional()
      .context(error::Outbox { path: &self.path })
  }

  pub fn commit(
    &mut self,
    at: Timestamp,
    commit: Commit,
  ) -> Result<Vec<Record>> {
    let mut state = self.state.clone();

    for event in &commit.events {
      state.apply(event)?;
    }

    let path = &self.path;

    let transaction = self
      .connection
      .transaction()
      .context(error::Transaction { path })?;

    let mut records = Vec::new();

    for event in commit.events {
      let sequence = transaction
        .query_row(
          "INSERT INTO events (at, event) VALUES (?1, ?2) RETURNING sequence",
          (i64::from(at), serde_json::to_string(&event).unwrap()),
          |row| row.get::<_, u64>(0),
        )
        .context(error::EventInsert { path })?;

      records.push(Record {
        at: Some(at),
        event,
        sequence,
      });
    }

    for enqueue in commit.enqueue {
      transaction
        .execute(
          "
            INSERT INTO outbox (
              id, command_id, thread_id, lane, effect, status, available_at,
              created_at, updated_at
            ) VALUES (
              lower(hex(randomblob(16))), ?1, ?2, ?3, ?4, ?5, ?6, ?6, ?6
            )
          ",
          (
            enqueue.command.to_string(),
            enqueue.thread.map(|thread| thread.to_string()),
            Self::LANE,
            enqueue.effect,
            OutboxStatus::Pending,
            i64::from(at),
          ),
        )
        .context(error::Outbox { path })?;
    }

    if let Some(receipt) = commit.receipt {
      transaction
        .execute(
          "
            INSERT OR IGNORE INTO receipts (
              command_id, sequence, status, response, accepted_at
            ) VALUES (?1, ?2, 'accepted', ?3, ?4)
          ",
          (
            receipt.command.to_string(),
            records.last().map_or(0, |record| record.sequence),
            receipt.response,
            i64::from(at),
          ),
        )
        .context(error::Receipt {
          command: receipt.command,
        })?;
    }

    if let Some(settle) = commit.settle {
      Self::settle(&transaction, path, at, settle)?;
    }

    transaction.commit().context(error::Transaction { path })?;

    self.state = state;

    Ok(records)
  }

  fn create(connection: &mut Connection, path: &Utf8Path) -> Result {
    let transaction = connection
      .transaction()
      .context(error::SchemaCreate { path })?;

    transaction
      .execute_batch(Self::SCHEMA)
      .context(error::SchemaCreate { path })?;

    transaction
      .pragma_update(None, "user_version", Self::version())
      .context(error::SchemaCreate { path })?;

    transaction.commit().context(error::SchemaCreate { path })
  }

  fn lock(path: &Utf8Path) -> Result<File> {
    let lock = Utf8PathBuf::from(format!("{path}.lock"));

    let file = File::options()
      .create(true)
      .truncate(false)
      .write(true)
      .open(&lock)
      .context(error::Lock { path: &lock })?;

    match file.try_lock() {
      Ok(()) => Ok(file),
      Err(TryLockError::WouldBlock) => error::Locked { path }.fail(),
      Err(TryLockError::Error(source)) => {
        Err(source).context(error::Lock { path: lock })
      }
    }
  }

  fn migrate(
    connection: &mut Connection,
    path: &Utf8Path,
    version: i64,
  ) -> Result {
    let backup = Self::backup_path(path, version);

    connection
      .execute("VACUUM INTO ?1", [backup.as_str()])
      .context(error::MigrateBackup { path: backup })?;

    let transaction = connection
      .transaction()
      .context(error::Migrate { path, version })?;

    for migration in migrations::MIGRATIONS
      .iter()
      .skip(usize::try_from(version - migrations::OLDEST).unwrap_or_default())
    {
      migration.run(&transaction, path, version)?;
    }

    transaction
      .pragma_update(None, "user_version", Self::version())
      .context(error::Migrate { path, version })?;

    transaction
      .commit()
      .context(error::Migrate { path, version })
  }

  pub fn open(path: &Utf8Path) -> Result<Self> {
    let lock = Self::lock(path)?;

    let mut connection =
      Connection::open(path).context(error::DatabaseOpen { path })?;

    let version = Self::schema_version(&connection)
      .context(error::SchemaVersionQuery { path })?;

    ensure! {
      version == 0 || (migrations::OLDEST..=Self::version()).contains(&version),
      error::SchemaVersionMismatch {
        actual: version,
        expected: Self::version(),
        oldest: migrations::OLDEST,
        path,
      },
    }

    if version == 0 {
      Self::create(&mut connection, path)?;
    } else if version < Self::version() {
      Self::migrate(&mut connection, path, version)?;
    }

    connection
      .execute(
        "UPDATE outbox SET status = ?1 WHERE status = ?2",
        (OutboxStatus::Pending, OutboxStatus::Running),
      )
      .context(error::Outbox { path })?;

    let mut state = State::default();

    for Record {
      sequence, event, ..
    } in Self::query(&connection, path, 0)?
    {
      state
        .apply(&event)
        .context(error::EventReplay { sequence })?;
    }

    Ok(Self {
      _lock: lock,
      connection,
      path: path.into(),
      state,
    })
  }

  fn query(
    connection: &Connection,
    path: &Utf8Path,
    after: u64,
  ) -> Result<Vec<Record>> {
    let mut statement = connection
      .prepare(
        "SELECT sequence, at, event FROM events WHERE sequence > ?1 ORDER BY sequence",
      )
      .context(error::EventQuery { path })?;

    let rows = statement
      .query_map([after], |row| {
        Ok((
          row.get::<_, u64>(0)?,
          row.get::<_, Option<i64>>(1)?,
          row.get::<_, String>(2)?,
        ))
      })
      .context(error::EventQuery { path })?;

    let mut records = Vec::new();

    for row in rows {
      let (sequence, at, json) = row.context(error::EventQuery { path })?;

      let event = serde_json::from_str::<Event>(&json)
        .context(error::EventDeserialize { sequence })?;

      records.push(Record {
        at: at.map(Timestamp::from),
        event,
        sequence,
      });
    }

    Ok(records)
  }

  pub fn receipt(&self, command: CommandId) -> Result<Option<String>> {
    self
      .connection
      .query_row(
        "SELECT response FROM receipts WHERE command_id = ?1",
        [command.to_string()],
        |row| row.get(0),
      )
      .optional()
      .context(error::Receipt { command })
  }

  pub fn records(&self, after: u64) -> Result<Vec<Record>> {
    Self::query(&self.connection, &self.path, after)
  }

  pub fn retry(
    &mut self,
    id: &EffectId,
    error: &str,
    available: Timestamp,
  ) -> Result {
    self
      .connection
      .execute(
        "
          UPDATE outbox
          SET status = ?4, attempts = attempts + 1, last_error = ?2,
            available_at = ?3, updated_at = ?3
          WHERE id = ?1
        ",
        (id, error, i64::from(available), OutboxStatus::Pending),
      )
      .context(error::Outbox { path: &self.path })?;

    Ok(())
  }

  pub fn schema_version(connection: &Connection) -> rusqlite::Result<i64> {
    connection.pragma_query_value(None, "user_version", |row| row.get(0))
  }

  fn settle(
    transaction: &Transaction,
    path: &Utf8Path,
    at: Timestamp,
    settle: Settle,
  ) -> Result {
    let (id, status, error) = match settle {
      Settle::Done { id } => (id, OutboxStatus::Done, None),
      Settle::Failed { error, id } => (id, OutboxStatus::Failed, Some(error)),
    };

    transaction
      .execute(
        "
          UPDATE outbox SET status = ?2, last_error = ?3, updated_at = ?4
          WHERE id = ?1
        ",
        (id, status, error, i64::from(at)),
      )
      .context(error::Outbox { path })?;

    Ok(())
  }

  #[must_use]
  pub fn state(&self) -> &State {
    &self.state
  }

  fn version() -> i64 {
    migrations::OLDEST
      + i64::try_from(migrations::MIGRATIONS.len()).unwrap_or_default()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::ProjectId, tempfile::TempDir};

  fn tempdir() -> (TempDir, Utf8PathBuf) {
    let dir = TempDir::new().unwrap();

    let path = Utf8PathBuf::try_from(dir.path().join("foo")).unwrap();

    (dir, path)
  }

  #[test]
  fn invalid_events_are_not_persisted() {
    let (_dir, path) = tempdir();

    let id = ThreadId::generate();

    assert_eq!(
      Store::open(&path)
        .unwrap()
        .append(Timestamp::from(1), Event::ThreadClosed { id })
        .unwrap_err()
        .to_string(),
      format!("thread `{id}` not found"),
    );

    assert_eq!(Store::open(&path).unwrap().state(), &State::default());
  }

  #[test]
  fn lock() {
    let (_dir, path) = tempdir();

    let store = Store::open(&path).unwrap();

    assert_eq!(
      Store::open(&path).err().unwrap().to_string(),
      format!("another mikage server is using `{path}`"),
    );

    drop(store);

    Store::open(&path).unwrap();
  }

  #[test]
  fn migrate() {
    let (_dir, path) = tempdir();

    assert_eq!(Store::backup_path(Utf8Path::new("foo"), 1), "foo.v1");

    Store::open(&path).unwrap();

    Store::open(&path).unwrap();

    assert!(!Store::backup_path(&path, Store::version()).exists());

    Connection::open(&path)
      .unwrap()
      .pragma_update(None, "user_version", migrations::OLDEST)
      .unwrap();

    Store::open(&path).unwrap();

    assert!(Store::backup_path(&path, migrations::OLDEST).exists());

    assert_eq!(
      Store::schema_version(&Connection::open(&path).unwrap()).unwrap(),
      Store::version(),
    );
  }

  #[test]
  fn outbox() {
    let (_dir, path) = tempdir();

    let mut store = Store::open(&path).unwrap();

    let command = CommandId::generate();

    let foo = ThreadId::generate();

    store
      .commit(
        Timestamp::from(1),
        Commit::new()
          .enqueue(command, foo, &"foo")
          .enqueue(command, foo, &"bar")
          .enqueue(command, ThreadId::generate(), &"baz"),
      )
      .unwrap();

    let claim = |store: &mut Store, now| {
      store.claim(Timestamp::from(now)).unwrap().map(|claim| {
        (
          serde_json::from_str::<String>(&claim.effect).unwrap(),
          claim.attempts,
        )
      })
    };

    assert_eq!(claim(&mut store, 1), Some(("foo".into(), 0)));

    assert_eq!(claim(&mut store, 1), Some(("baz".into(), 0)));

    assert_eq!(claim(&mut store, 1), None);

    drop(store);

    let mut store = Store::open(&path).unwrap();

    let id = store.claim(Timestamp::from(1)).unwrap();

    assert_eq!(
      id.as_ref().map(|claim| claim.effect.as_str()),
      Some(r#""foo""#),
    );

    let id = id.unwrap().id;

    store.retry(&id, "qux", Timestamp::from(5)).unwrap();

    assert_eq!(claim(&mut store, 4), Some(("baz".into(), 0)));

    assert_eq!(claim(&mut store, 4), None);

    assert_eq!(claim(&mut store, 5), Some(("foo".into(), 1)));

    assert_eq!(store.attempts(command).unwrap(), [1, 0, 0]);

    store
      .commit(
        Timestamp::from(6),
        Commit::new().settle(Settle::Done { id }),
      )
      .unwrap();

    assert_eq!(claim(&mut store, 6), Some(("bar".into(), 0)));
  }

  #[test]
  fn receipt() {
    let (_dir, path) = tempdir();

    let mut store = Store::open(&path).unwrap();

    let command = CommandId::generate();

    assert_eq!(store.receipt(command).unwrap(), None);

    store
      .commit(
        Timestamp::from(1),
        Commit::new().receipt(command, &Response::Done),
      )
      .unwrap();

    assert_eq!(
      store.receipt(command).unwrap(),
      Some(r#"{"type":"done"}"#.into()),
    );
  }

  #[test]
  fn reopen() {
    let (_dir, path) = tempdir();

    let mut store = Store::open(&path).unwrap();

    let id = ProjectId::generate();

    let created = Event::ProjectCreated {
      id,
      name: "bar".into(),
      root: "/baz".into(),
    };

    store.append(Timestamp::from(1), created.clone()).unwrap();

    let state = store.state().clone();

    drop(store);

    let reopened = Store::open(&path).unwrap();

    assert_eq!(reopened.state(), &state);

    assert_eq!(
      reopened.state().projects().keys().collect::<Vec<_>>(),
      [&id]
    );

    assert_eq!(
      reopened.records(0).unwrap(),
      [Record {
        at: Some(Timestamp::from(1)),
        event: created,
        sequence: 1,
      }],
    );

    assert_eq!(reopened.records(1).unwrap(), []);

    assert!(!Store::backup_path(&path, 5).exists());
  }

  #[test]
  fn schema_version_mismatch() {
    #[track_caller]
    fn case(version: i64) {
      let (_dir, path) = tempdir();

      Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", version)
        .unwrap();

      assert_eq!(
        Store::open(&path).err().unwrap().to_string(),
        format!(
          "database `{path}` has schema version `{version}`, but this mikage reads \
          `{}` to `{}`: remove it to start over",
          migrations::OLDEST,
          Store::version(),
        ),
      );
    }

    case(migrations::OLDEST - 1);
    case(Store::version() + 1);
  }
}

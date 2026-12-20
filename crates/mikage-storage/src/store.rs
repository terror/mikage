use super::*;

pub struct Store {
  connection: Connection,
  state: State,
}

impl Store {
  const BASE: &str = "
    CREATE TABLE events (
      sequence INTEGER PRIMARY KEY AUTOINCREMENT,
      event TEXT NOT NULL
    ) STRICT;
  ";

  const BASE_VERSION: i64 = 2;

  const COLUMNS: &str = "
    ALTER TABLE events ADD COLUMN at INTEGER;

    ALTER TABLE events ADD COLUMN command_id TEXT;

    ALTER TABLE events ADD COLUMN thread_id TEXT;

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

  const MIGRATIONS: [&str; 2] = [Self::TRANSCRIPTS, Self::COLUMNS];

  const SCHEMA_VERSION: i64 = 4;

  const TRANSCRIPTS: &str = "
    UPDATE events SET event = json_set(
      json_remove(event, '$.response'),
      '$.transcript',
      json(CASE json_extract(event, '$.response')
        WHEN '' THEN '[]'
        ELSE json_array(json_object(
          'type', 'message',
          'text', json_extract(event, '$.response')
        ))
      END)
    )
    WHERE json_extract(event, '$.type') IN ('run-completed', 'run-failed');
  ";

  pub fn append(&mut self, at: Timestamp, event: Event) -> Result<Record> {
    Ok(
      self
        .commit(
          at,
          Commit {
            events: vec![event],
            ..Commit::default()
          },
        )?
        .remove(0),
    )
  }

  pub fn claim(&mut self, now: Timestamp) -> Result<Option<Claim>> {
    self
      .connection
      .query_row(
        "
          UPDATE outbox SET status = 'running', updated_at = ?1
          WHERE id = (
            SELECT id FROM outbox AS head
            WHERE status = 'pending'
              AND available_at <= ?1
              AND NOT EXISTS (
                SELECT 1 FROM outbox AS earlier
                WHERE earlier.thread_id IS head.thread_id
                  AND earlier.status IN ('pending', 'running')
                  AND earlier.rowid < head.rowid
              )
            ORDER BY rowid
            LIMIT 1
          )
          RETURNING id, effect, attempts
        ",
        [i64::from(now)],
        |row| {
          Ok(Claim {
            attempts: row.get(2)?,
            effect: row.get(1)?,
            id: row.get(0)?,
          })
        },
      )
      .optional()
      .context(error::Outbox)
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

    let transaction =
      self.connection.transaction().context(error::Transaction)?;

    let mut records = Vec::new();

    for event in commit.events {
      let sequence = transaction
        .query_row(
          "INSERT INTO events (at, event) VALUES (?1, ?2) RETURNING sequence",
          (i64::from(at), serde_json::to_string(&event).unwrap()),
          |row| row.get::<_, u64>(0),
        )
        .context(error::EventInsert)?;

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
              lower(hex(randomblob(16))), ?1, ?2, 'default', ?3, 'pending',
              ?4, ?4, ?4
            )
          ",
          (
            enqueue.command.to_string(),
            enqueue.thread.map(|thread| thread.to_string()),
            enqueue.effect,
            i64::from(at),
          ),
        )
        .context(error::Outbox)?;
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
        .context(error::Receipt)?;
    }

    if let Some(settle) = commit.settle {
      Self::settle(&transaction, at, settle)?;
    }

    transaction.commit().context(error::Transaction)?;

    self.state = state;

    Ok(records)
  }

  fn migrate(connection: &mut Connection, version: i64) -> Result {
    let transaction = connection.transaction().context(error::SchemaMigrate)?;

    if version == 0 {
      transaction
        .execute_batch(Self::BASE)
        .context(error::SchemaMigrate)?;
    }

    let applied = version.max(Self::BASE_VERSION) - Self::BASE_VERSION;

    for migration in Self::MIGRATIONS
      .iter()
      .skip(usize::try_from(applied).unwrap_or_default())
    {
      transaction
        .execute_batch(migration)
        .context(error::SchemaMigrate)?;
    }

    transaction
      .pragma_update(None, "user_version", Self::SCHEMA_VERSION)
      .context(error::SchemaMigrate)?;

    transaction.commit().context(error::SchemaMigrate)?;

    Ok(())
  }

  pub fn open(path: &Utf8Path) -> Result<Self> {
    let mut connection =
      Connection::open(path).context(error::DatabaseOpen { path })?;

    let version = connection
      .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
      .context(error::SchemaVersionQuery)?;

    ensure! {
      version == 0
        || (Self::BASE_VERSION..=Self::SCHEMA_VERSION).contains(&version),
      error::SchemaVersionMismatch {
        actual: version,
        expected: Self::SCHEMA_VERSION,
      },
    }

    if version < Self::SCHEMA_VERSION {
      Self::migrate(&mut connection, version)?;
    }

    connection
      .execute(
        "UPDATE outbox SET status = 'pending' WHERE status = 'running'",
        [],
      )
      .context(error::Outbox)?;

    let mut state = State::default();

    for Record {
      sequence, event, ..
    } in Self::query(&connection, 0)?
    {
      state
        .apply(&event)
        .context(error::EventReplay { sequence })?;
    }

    Ok(Self { connection, state })
  }

  fn query(connection: &Connection, after: u64) -> Result<Vec<Record>> {
    let mut statement = connection
      .prepare(
        "SELECT sequence, at, event FROM events WHERE sequence > ?1 ORDER BY sequence",
      )
      .context(error::EventQuery)?;

    let rows = statement
      .query_map([after], |row| {
        Ok((
          row.get::<_, u64>(0)?,
          row.get::<_, Option<i64>>(1)?,
          row.get::<_, String>(2)?,
        ))
      })
      .context(error::EventQuery)?;

    let mut records = Vec::new();

    for row in rows {
      let (sequence, at, json) = row.context(error::EventQuery)?;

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
      .context(error::Receipt)
  }

  pub fn records(&self, after: u64) -> Result<Vec<Record>> {
    Self::query(&self.connection, after)
  }

  pub fn retry(
    &mut self,
    id: &str,
    error: &str,
    available: Timestamp,
  ) -> Result {
    self
      .connection
      .execute(
        "
          UPDATE outbox
          SET status = 'pending', attempts = attempts + 1, last_error = ?2,
            available_at = ?3, updated_at = ?3
          WHERE id = ?1
        ",
        (id, error, i64::from(available)),
      )
      .context(error::Outbox)?;

    Ok(())
  }

  fn settle(
    transaction: &Transaction,
    at: Timestamp,
    settle: Settle,
  ) -> Result {
    let (id, status, error) = match settle {
      Settle::Done { id } => (id, "done", None),
      Settle::Failed { error, id } => (id, "failed", Some(error)),
    };

    transaction
      .execute(
        "
          UPDATE outbox SET status = ?2, last_error = ?3, updated_at = ?4
          WHERE id = ?1
        ",
        (id, status, error, i64::from(at)),
      )
      .context(error::Outbox)?;

    Ok(())
  }

  #[must_use]
  pub fn state(&self) -> &State {
    &self.state
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*, camino::Utf8PathBuf, mikage_protocol::ProjectId,
    tempfile::TempDir,
  };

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
  fn migrate() {
    let (_dir, path) = tempdir();

    let mut connection = Connection::open(&path).unwrap();

    connection.execute_batch(Store::BASE).unwrap();

    connection
      .execute_batch(
        r#"
          INSERT INTO events (event) VALUES
            ('{"type":"run-completed","id":"foo","response":"bar","stop_reason":"end-turn"}'),
            ('{"type":"run-failed","id":"foo","message":"bar","response":""}'),
            ('{"type":"thread-closed","id":"foo"}');
        "#,
      )
      .unwrap();

    Store::migrate(&mut connection, 2).unwrap();

    let events = connection
      .prepare("SELECT at, event FROM events ORDER BY sequence")
      .unwrap()
      .query_map([], |row| {
        Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, String>(1)?))
      })
      .unwrap()
      .collect::<Result<Vec<_>, _>>()
      .unwrap();

    assert_eq!(
      events,
      [
        (
          None,
          r#"{"type":"run-completed","id":"foo","stop_reason":"end-turn","transcript":[{"type":"message","text":"bar"}]}"#.into(),
        ),
        (
          None,
          r#"{"type":"run-failed","id":"foo","message":"bar","transcript":[]}"#.into(),
        ),
        (None, r#"{"type":"thread-closed","id":"foo"}"#.into()),
      ],
    );

    assert_eq!(
      connection
        .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
        .unwrap(),
      4,
    );

    assert_eq!(
      connection
        .query_row(
          "SELECT length(value) FROM metadata WHERE key = 'epoch'",
          [],
          |row| row.get::<_, i64>(0),
        )
        .unwrap(),
      32,
    );
  }

  #[test]
  fn outbox() {
    let (_dir, path) = tempdir();

    let mut store = Store::open(&path).unwrap();

    let command = CommandId::generate();

    let foo = ThreadId::generate();

    let enqueue = |effect: &str, thread| Enqueue {
      command,
      effect: effect.into(),
      thread: Some(thread),
    };

    store
      .commit(
        Timestamp::from(1),
        Commit {
          enqueue: vec![
            enqueue("foo", foo),
            enqueue("bar", foo),
            enqueue("baz", ThreadId::generate()),
          ],
          ..Commit::default()
        },
      )
      .unwrap();

    let claim = |store: &mut Store, now| {
      store
        .claim(Timestamp::from(now))
        .unwrap()
        .map(|claim| (claim.effect, claim.attempts))
    };

    assert_eq!(claim(&mut store, 1), Some(("foo".into(), 0)));

    assert_eq!(claim(&mut store, 1), Some(("baz".into(), 0)));

    assert_eq!(claim(&mut store, 1), None);

    let id = Store::open(&path)
      .unwrap()
      .claim(Timestamp::from(1))
      .unwrap();

    assert_eq!(id.as_ref().map(|claim| claim.effect.as_str()), Some("foo"));

    let id = id.unwrap().id;

    store.retry(&id, "qux", Timestamp::from(5)).unwrap();

    assert_eq!(claim(&mut store, 4), Some(("baz".into(), 0)));

    assert_eq!(claim(&mut store, 4), None);

    assert_eq!(claim(&mut store, 5), Some(("foo".into(), 1)));

    store
      .commit(
        Timestamp::from(6),
        Commit {
          settle: Some(Settle::Done { id }),
          ..Commit::default()
        },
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
        Commit {
          receipt: Some(Receipt {
            command,
            response: "foo".into(),
          }),
          ..Commit::default()
        },
      )
      .unwrap();

    assert_eq!(store.receipt(command).unwrap(), Some("foo".into()));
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

    let reopened = Store::open(&path).unwrap();

    assert_eq!(reopened.state(), store.state());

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
          "database schema version `{version}` does not match expected `4`"
        ),
      );
    }

    case(1);
    case(5);
  }
}

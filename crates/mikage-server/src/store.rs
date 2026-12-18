use super::*;

pub(crate) struct Store {
  connection: Connection,
  state: State,
}

impl Store {
  const MIGRATION: &str = "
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

  const SCHEMA: &str = "
    CREATE TABLE events (
      sequence INTEGER PRIMARY KEY AUTOINCREMENT,
      event TEXT NOT NULL
    ) STRICT;
  ";

  const SCHEMA_VERSION: i64 = 3;

  pub(crate) fn append(&mut self, event: Event) -> Result<Record> {
    let mut state = self.state.clone();

    state.apply(&event)?;

    let sequence = self
      .connection
      .query_row(
        "INSERT INTO events (event) VALUES (?1) RETURNING sequence",
        [serde_json::to_string(&event).unwrap()],
        |row| row.get::<_, u64>(0),
      )
      .context(error::EventInsert)?;

    self.state = state;

    Ok(Record { event, sequence })
  }

  fn create_schema(connection: &mut Connection) -> Result {
    let transaction = connection.transaction().context(error::SchemaCreate)?;

    transaction
      .execute_batch(Self::SCHEMA)
      .context(error::SchemaCreate)?;

    transaction
      .pragma_update(None, "user_version", Self::SCHEMA_VERSION)
      .context(error::SchemaCreate)?;

    transaction.commit().context(error::SchemaCreate)?;

    Ok(())
  }

  fn migrate(connection: &mut Connection) -> Result {
    let transaction = connection.transaction().context(error::SchemaMigrate)?;

    transaction
      .execute_batch(Self::MIGRATION)
      .context(error::SchemaMigrate)?;

    transaction
      .pragma_update(None, "user_version", Self::SCHEMA_VERSION)
      .context(error::SchemaMigrate)?;

    transaction.commit().context(error::SchemaMigrate)?;

    Ok(())
  }

  pub(crate) fn open(path: &Utf8Path) -> Result<Self> {
    let mut connection =
      Connection::open(path).context(error::DatabaseOpen { path })?;

    let version = connection
      .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
      .context(error::SchemaVersionQuery)?;

    if version == 0 {
      Self::create_schema(&mut connection)?;
    } else if version == Self::SCHEMA_VERSION - 1 {
      Self::migrate(&mut connection)?;
    } else {
      ensure! {
        version == Self::SCHEMA_VERSION,
        error::SchemaVersionMismatch {
          actual: version,
          expected: Self::SCHEMA_VERSION,
        },
      }
    }

    let mut state = State::default();

    for Record { event, sequence } in Self::query(&connection, 0)? {
      state
        .apply(&event)
        .context(error::EventReplay { sequence })?;
    }

    Ok(Self { connection, state })
  }

  fn query(connection: &Connection, after: u64) -> Result<Vec<Record>> {
    let mut statement = connection
      .prepare(
        "SELECT sequence, event FROM events WHERE sequence > ?1 ORDER BY sequence",
      )
      .context(error::EventQuery)?;

    let rows = statement
      .query_map([after], |row| {
        Ok((row.get::<_, u64>(0)?, row.get::<_, String>(1)?))
      })
      .context(error::EventQuery)?;

    let mut records = Vec::new();

    for row in rows {
      let (sequence, json) = row.context(error::EventQuery)?;

      let event = serde_json::from_str::<Event>(&json)
        .context(error::EventDeserialize { sequence })?;

      records.push(Record { event, sequence });
    }

    Ok(records)
  }

  pub(crate) fn records(&self, after: u64) -> Result<Vec<Record>> {
    Self::query(&self.connection, after)
  }

  pub(crate) fn state(&self) -> &State {
    &self.state
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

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
        .append(Event::ThreadClosed { id })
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

    connection.execute_batch(Store::SCHEMA).unwrap();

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

    Store::migrate(&mut connection).unwrap();

    let events = connection
      .prepare("SELECT event FROM events ORDER BY sequence")
      .unwrap()
      .query_map([], |row| row.get::<_, String>(0))
      .unwrap()
      .collect::<Result<Vec<_>, _>>()
      .unwrap();

    assert_eq!(
      events,
      [
        r#"{"type":"run-completed","id":"foo","stop_reason":"end-turn","transcript":[{"type":"message","text":"bar"}]}"#,
        r#"{"type":"run-failed","id":"foo","message":"bar","transcript":[]}"#,
        r#"{"type":"thread-closed","id":"foo"}"#,
      ],
    );

    assert_eq!(
      connection
        .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
        .unwrap(),
      3,
    );
  }

  #[test]
  fn reopen() {
    let (_dir, path) = tempdir();

    let mut store = Store::open(&path).unwrap();

    let created = Event::ProjectCreated {
      id: ProjectId::generate(),
      name: "bar".into(),
      root: "/baz".into(),
    };

    store.append(created.clone()).unwrap();

    let reopened = Store::open(&path).unwrap();

    assert_eq!(reopened.state(), store.state());

    assert_eq!(
      reopened.records(0).unwrap(),
      [Record {
        event: created,
        sequence: 1,
      }],
    );

    assert_eq!(reopened.records(1).unwrap(), []);
  }

  #[test]
  fn schema_version_mismatch() {
    let (_dir, path) = tempdir();

    Connection::open(&path)
      .unwrap()
      .pragma_update(None, "user_version", 4)
      .unwrap();

    assert_eq!(
      Store::open(&path).err().unwrap().to_string(),
      "database schema version `4` does not match expected `3`",
    );
  }
}

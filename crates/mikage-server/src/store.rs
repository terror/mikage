use super::*;

pub(crate) struct Store {
  connection: Connection,
  state: State,
}

impl Store {
  const SCHEMA: &str = "
    CREATE TABLE events (
      sequence INTEGER PRIMARY KEY AUTOINCREMENT,
      event TEXT NOT NULL
    ) STRICT;
  ";

  const SCHEMA_VERSION: i64 = 1;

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

  pub(crate) fn open(path: &Utf8Path) -> Result<Self> {
    let mut connection =
      Connection::open(path).context(error::DatabaseOpen { path })?;

    let version = connection
      .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
      .context(error::SchemaVersionQuery)?;

    if version == 0 {
      Self::create_schema(&mut connection)?;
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
  fn reopen() {
    let (_dir, path) = tempdir();

    let mut store = Store::open(&path).unwrap();

    let created = Event::ThreadCreated {
      id: ThreadId::generate(),
      repository: "/bar".into(),
      title: "baz".into(),
      worktree: "/qux".into(),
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
      .pragma_update(None, "user_version", 2)
      .unwrap();

    assert_eq!(
      Store::open(&path).err().unwrap().to_string(),
      "database schema version `2` does not match expected `1`",
    );
  }
}

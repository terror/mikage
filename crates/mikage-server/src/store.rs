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

  pub(crate) fn append(&mut self, event: &Event) -> Result {
    let mut state = self.state.clone();

    state.apply(event)?;

    self
      .connection
      .execute(
        "INSERT INTO events (event) VALUES (?1)",
        [serde_json::to_string(event).unwrap()],
      )
      .context(error::EventInsert)?;

    self.state = state;

    Ok(())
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

    let state = Self::replay(&connection)?;

    Ok(Self { connection, state })
  }

  fn replay(connection: &Connection) -> Result<State> {
    let mut statement = connection
      .prepare("SELECT sequence, event FROM events ORDER BY sequence")
      .context(error::EventQuery)?;

    let rows = statement
      .query_map([], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
      })
      .context(error::EventQuery)?;

    let mut state = State::default();

    for row in rows {
      let (sequence, json) = row.context(error::EventQuery)?;

      let event = serde_json::from_str::<Event>(&json)
        .context(error::EventDeserialize { sequence })?;

      state
        .apply(&event)
        .context(error::EventReplay { sequence })?;
    }

    Ok(state)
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
        .append(&Event::ThreadClosed { id })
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

    store
      .append(&Event::ThreadCreated {
        id: ThreadId::generate(),
        repository: "/bar".into(),
        title: "baz".into(),
        worktree: "/qux".into(),
      })
      .unwrap();

    assert_eq!(Store::open(&path).unwrap().state(), store.state());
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

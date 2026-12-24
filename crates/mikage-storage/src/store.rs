use super::*;

pub struct Store {
  database: Database,
  state: State,
}

impl Store {
  pub const SCHEMA_VERSION: u64 = migrations::MIGRATIONS.len() as u64;

  pub fn any_effect(
    &self,
    mut predicate: impl FnMut(&EffectId, &str) -> bool,
  ) -> Result<bool> {
    for result in self
      .database
      .begin_read()?
      .open_table(EFFECT_ID_TO_OUTBOX_ENTRY)?
      .iter()?
    {
      let (id, entry) = result?;

      if predicate(&EffectId(id.value()), &entry.value().effect) {
        return Ok(true);
      }
    }

    Ok(false)
  }

  pub fn attempts(&self, command: CommandId) -> Result<Vec<u32>> {
    let transaction = self.database.begin_read()?;

    let mut attempts = Vec::new();

    for definition in [EFFECT_ID_TO_OUTBOX_ENTRY, EFFECT_ID_TO_SETTLED_ENTRY] {
      for result in transaction.open_table(definition)?.iter()? {
        let (id, entry) = result?;

        let entry = entry.value();

        if entry.command == command {
          attempts.push((id.value(), entry.attempts));
        }
      }
    }

    attempts.sort_unstable();

    Ok(attempts.into_iter().map(|(_, attempts)| attempts).collect())
  }

  pub fn claim(&mut self, now: Timestamp) -> Result<Option<Claim>> {
    let transaction = self.database.begin_write()?;

    let mut outbox = transaction.open_table(EFFECT_ID_TO_OUTBOX_ENTRY)?;

    let Some((id, mut entry)) = Self::head(&outbox, now)? else {
      drop(outbox);
      transaction.abort()?;
      return Ok(None);
    };

    entry.status = OutboxStatus::Running;

    outbox.insert(id, &entry)?;

    drop(outbox);

    transaction.commit()?;

    Ok(Some(Claim {
      attempts: entry.attempts,
      command: entry.command,
      effect: entry.effect,
      id: EffectId(id),
    }))
  }

  pub fn commit(
    &mut self,
    at: Timestamp,
    commit: Commit,
    durable: &State,
  ) -> Result<Vec<Record>> {
    if let Some(Receipt { command, .. }) = commit.receipt {
      ensure! {
        self.receipt(command)?.is_none(),
        error::Duplicate { command },
      }
    }

    let result = commit
      .events
      .iter()
      .try_for_each(|event| self.state.apply_at(event, Some(at)))
      .map_err(Error::from)
      .and_then(|()| self.write(at, commit));

    if result.is_err() {
      self.state.clone_from(durable);
    }

    result
  }

  fn enqueue(
    transaction: &WriteTransaction,
    at: Timestamp,
    enqueue: Vec<Enqueue>,
  ) -> Result {
    let mut statistics = transaction.open_table(STATISTIC_TO_VALUE)?;

    let mut outbox = transaction.open_table(EFFECT_ID_TO_OUTBOX_ENTRY)?;

    let first = Statistic::Effects.get(&statistics)?.unwrap_or_default();

    let count = u64::try_from(enqueue.len()).unwrap();

    for (id, enqueue) in (first..).zip(enqueue) {
      outbox.insert(
        id,
        OutboxEntry {
          attempts: 0,
          available: at,
          command: enqueue.command,
          effect: enqueue.effect,
          error: None,
          status: OutboxStatus::Pending,
          thread: enqueue.thread,
        },
      )?;
    }

    statistics.insert(Statistic::Effects.key(), first + count)?;

    Ok(())
  }

  fn head(
    outbox: &impl ReadableTable<u64, OutboxEntry>,
    now: Timestamp,
  ) -> Result<Option<(u64, OutboxEntry)>> {
    let mut blocked = HashSet::new();

    for result in outbox.iter()? {
      let (id, entry) = result?;

      let entry = entry.value();

      if entry.status == OutboxStatus::Pending
        && entry.available <= now
        && entry.thread.is_none_or(|thread| !blocked.contains(&thread))
      {
        return Ok(Some((id.value(), entry)));
      }

      blocked.extend(entry.thread);
    }

    Ok(None)
  }

  pub fn open(path: &Utf8Path) -> Result<Self> {
    Self::open_with(path, migrations::MIGRATIONS)
  }

  fn open_with(path: &Utf8Path, migrations: &[Migration]) -> Result<Self> {
    let backend = Backend::open(path).context(error::BackendOpen { path })?;

    let database = match Database::builder().create_with_backend(backend) {
      Ok(database) => database,
      Err(DatabaseError::DatabaseAlreadyOpen) => {
        return error::Locked { path }.fail();
      }
      Err(source) => return Err(source).context(error::DatabaseOpen { path }),
    };

    let expected = u64::try_from(migrations.len()).unwrap();

    let transaction = database.begin_write()?;

    let fresh = transaction.list_tables()?.next().is_none();

    {
      let mut statistics = transaction.open_table(STATISTIC_TO_VALUE)?;

      let actual = if fresh {
        expected
      } else {
        Statistic::Schema
          .get(&statistics)?
          .context(error::SchemaVersionMissing { path })?
      };

      ensure! {
        actual <= expected,
        error::SchemaVersionMismatch {
          actual,
          expected,
          path,
        },
      }

      for migration in &migrations[usize::try_from(actual).unwrap()..] {
        migration.run(&transaction)?;
      }

      statistics.insert(Statistic::Schema.key(), expected)?;
    }

    transaction.open_table(COMMAND_ID_TO_RESPONSE)?;

    transaction.open_table(EFFECT_ID_TO_SETTLED_ENTRY)?;

    transaction.open_table(SEQUENCE_NUMBER_TO_EVENT)?;

    Self::recover(&transaction)?;

    transaction.commit()?;

    let state = Self::replay(&database)?;

    Ok(Self { database, state })
  }

  fn query(database: &Database, after: u64) -> Result<Vec<Record>> {
    let transaction = database.begin_read()?;

    let events = transaction.open_table(SEQUENCE_NUMBER_TO_EVENT)?;

    let mut records = Vec::new();

    for result in events.range((Bound::Excluded(after), Bound::Unbounded))? {
      let (sequence, value) = result?;

      let sequence = sequence.value();

      let (at, json) = value.value();

      let event = serde_json::from_str::<Event>(json)
        .context(error::EventDeserialize { sequence })?;

      records.push(Record {
        at: Some(Timestamp::from(at)),
        event,
        sequence,
      });
    }

    Ok(records)
  }

  pub fn receipt(&self, command: CommandId) -> Result<Option<String>> {
    Ok(
      self
        .database
        .begin_read()?
        .open_table(COMMAND_ID_TO_RESPONSE)?
        .get(command.to_string().as_str())?
        .map(|response| response.value().to_owned()),
    )
  }

  pub fn records(&self, after: u64) -> Result<Vec<Record>> {
    Self::query(&self.database, after)
  }

  fn recover(transaction: &WriteTransaction) -> Result {
    let mut outbox = transaction.open_table(EFFECT_ID_TO_OUTBOX_ENTRY)?;

    let mut running = Vec::new();

    for result in outbox.iter()? {
      let (id, entry) = result?;

      let entry = entry.value();

      if entry.status == OutboxStatus::Running {
        running.push((id.value(), entry));
      }
    }

    for (id, mut entry) in running {
      entry.status = OutboxStatus::Pending;

      outbox.insert(id, entry)?;
    }

    Ok(())
  }

  fn replay(database: &Database) -> Result<State> {
    let mut state = State::default();

    for Record {
      at,
      event,
      sequence,
    } in Self::query(database, 0)?
    {
      state
        .apply_at(&event, at)
        .context(error::EventReplay { sequence })?;
    }

    Ok(state)
  }

  pub fn retry(
    &mut self,
    id: &EffectId,
    error: &str,
    available: Timestamp,
  ) -> Result {
    let transaction = self.database.begin_write()?;

    {
      let mut outbox = transaction.open_table(EFFECT_ID_TO_OUTBOX_ENTRY)?;

      let entry = outbox.get(id.0)?.map(|entry| entry.value());

      if let Some(mut entry) = entry {
        entry.attempts += 1;
        entry.available = available;
        entry.error = Some(error.into());
        entry.status = OutboxStatus::Pending;

        outbox.insert(id.0, entry)?;
      }
    }

    transaction.commit()?;

    Ok(())
  }

  fn settle(transaction: &WriteTransaction, settle: Settle) -> Result {
    let (id, status, error) = match settle {
      Settle::Done { id } => (id, OutboxStatus::Done, None),
      Settle::Failed { error, id } => (id, OutboxStatus::Failed, Some(error)),
    };

    let entry = transaction
      .open_table(EFFECT_ID_TO_OUTBOX_ENTRY)?
      .remove(id.0)?
      .map(|entry| entry.value());

    if let Some(mut entry) = entry {
      entry.error = error;
      entry.status = status;

      transaction
        .open_table(EFFECT_ID_TO_SETTLED_ENTRY)?
        .insert(id.0, entry)?;
    }

    Ok(())
  }

  #[must_use]
  pub fn state(&self) -> &State {
    &self.state
  }

  fn write(&self, at: Timestamp, commit: Commit) -> Result<Vec<Record>> {
    let transaction = self.database.begin_write()?;

    let mut records = Vec::new();

    {
      let mut events = transaction.open_table(SEQUENCE_NUMBER_TO_EVENT)?;

      let first = events
        .last()?
        .map_or(1, |(sequence, _)| sequence.value() + 1);

      for (sequence, event) in (first..).zip(commit.events) {
        events.insert(
          sequence,
          (
            i64::from(at),
            serde_json::to_string(&event).unwrap().as_str(),
          ),
        )?;

        records.push(Record {
          at: Some(at),
          event,
          sequence,
        });
      }
    }

    if !commit.enqueue.is_empty() {
      Self::enqueue(&transaction, at, commit.enqueue)?;
    }

    if let Some(receipt) = commit.receipt {
      transaction.open_table(COMMAND_ID_TO_RESPONSE)?.insert(
        receipt.command.to_string().as_str(),
        receipt.response.as_str(),
      )?;
    }

    if let Some(settle) = commit.settle {
      Self::settle(&transaction, settle)?;
    }

    transaction.commit()?;

    Ok(records)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::ProjectId, tempfile::TempDir};

  fn effect(
    command: CommandId,
    thread: impl Into<Option<ThreadId>>,
    effect: &str,
  ) -> Enqueue {
    Enqueue {
      command,
      effect: serde_json::to_string(effect).unwrap(),
      thread: thread.into(),
    }
  }

  fn tempdir() -> (TempDir, Utf8PathBuf) {
    let dir = TempDir::new().unwrap();

    let path = Utf8PathBuf::try_from(dir.path().join("foo")).unwrap();

    (dir, path)
  }

  #[test]
  fn invalid_events_are_not_persisted() {
    let (_dir, path) = tempdir();

    let id = ThreadId::generate();

    let mut store = Store::open(&path).unwrap();

    assert_eq!(
      store
        .commit(
          Timestamp::from(1),
          Commit::new()
            .event(Event::ProjectCreated {
              id: ProjectId::generate(),
              name: "foo".into(),
              root: "/foo".into(),
            })
            .event(Event::ThreadClosed { id }),
          &State::default()
        )
        .unwrap_err()
        .to_string(),
      format!("thread `{id}` not found"),
    );

    assert_eq!(store.state(), &State::default());

    drop(store);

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

    let mut store = Store::open_with(&path, &[]).unwrap();

    let id = ProjectId::generate();

    store
      .commit(
        Timestamp::from(1),
        Commit::new()
          .event(Event::ProjectCreated {
            id,
            name: "foo".into(),
            root: "/foo".into(),
          })
          .effect(effect(CommandId::generate(), ThreadId::generate(), "foo")),
        &State::default(),
      )
      .unwrap();

    drop(store);

    let migrations = [
      Migration::Additive("foo"),
      Migration::Events("bar", |event| {
        let name = format!("{}bar", event["name"].as_str().unwrap());
        event["name"] = name.into();
      }),
      Migration::Effects("baz", |effect| {
        *effect = format!("{}bar", effect.as_str().unwrap()).into();
      }),
    ];

    Store::open_with(&path, &migrations).unwrap();

    let mut store = Store::open_with(&path, &migrations).unwrap();

    assert_eq!(
      store.records(0).unwrap(),
      [Record {
        at: Some(Timestamp::from(1)),
        event: Event::ProjectCreated {
          id,
          name: "foobar".into(),
          root: "/foo".into(),
        },
        sequence: 1,
      }],
    );

    assert_eq!(store.state().projects()[&id].name, "foobar");

    assert_eq!(
      store.claim(Timestamp::from(1)).unwrap().unwrap().effect,
      r#""foobar""#,
    );

    drop(store);

    assert_eq!(
      Store::open_with(&path, &migrations[..1])
        .err()
        .unwrap()
        .to_string(),
      format!(
        "database `{path}` has schema version `3`, but this mikage reads up \
        to `1`: upgrade mikage"
      ),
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
          .effect(effect(command, foo, "foo"))
          .effect(effect(command, foo, "bar")),
        &State::default(),
      )
      .unwrap();

    store
      .commit(
        Timestamp::from(1),
        Commit::new().effect(effect(command, ThreadId::generate(), "baz")),
        &State::default(),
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

    store
      .commit(
        Timestamp::from(6),
        Commit::new().settle(Settle::Done { id }),
        &State::default(),
      )
      .unwrap();

    assert_eq!(store.attempts(command).unwrap(), [1, 0, 0]);

    assert_eq!(claim(&mut store, 6), Some(("bar".into(), 0)));

    store
      .commit(
        Timestamp::from(6),
        Commit::new()
          .effect(effect(command, None, "foo"))
          .effect(effect(command, None, "bar")),
        &State::default(),
      )
      .unwrap();

    assert_eq!(claim(&mut store, 6), Some(("foo".into(), 0)));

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
        &State::default(),
      )
      .unwrap();

    assert_eq!(
      store.receipt(command).unwrap(),
      Some(r#"{"type":"done"}"#.into()),
    );

    assert_eq!(
      store
        .commit(
          Timestamp::from(2),
          Commit::new()
            .event(Event::ProjectCreated {
              id: ProjectId::generate(),
              name: "foo".into(),
              root: "/foo".into(),
            })
            .receipt(command, &Response::Done),
          &State::default(),
        )
        .unwrap_err()
        .to_string(),
      format!("command `{command}` has already run"),
    );

    assert_eq!(store.state(), &State::default());

    assert_eq!(store.records(0).unwrap(), []);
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

    store
      .commit(
        Timestamp::from(1),
        Commit::new().event(created.clone()),
        &State::default(),
      )
      .unwrap();

    let second = Event::ProjectCreated {
      id: ProjectId::generate(),
      name: "qux".into(),
      root: "/qux".into(),
    };

    store
      .commit(
        Timestamp::from(2),
        Commit::new().event(second.clone()),
        &State::default(),
      )
      .unwrap();

    let state = store.state().clone();

    drop(store);

    let reopened = Store::open(&path).unwrap();

    assert_eq!(reopened.state(), &state);

    assert_eq!(reopened.state().projects()[&id].name, "bar");

    assert_eq!(
      reopened.records(0).unwrap(),
      [
        Record {
          at: Some(Timestamp::from(1)),
          event: created,
          sequence: 1,
        },
        Record {
          at: Some(Timestamp::from(2)),
          event: second.clone(),
          sequence: 2,
        },
      ],
    );

    assert_eq!(
      reopened.records(1).unwrap(),
      [Record {
        at: Some(Timestamp::from(2)),
        event: second,
        sequence: 2,
      }],
    );
  }

  #[test]
  fn schema_version_missing() {
    let (_dir, path) = tempdir();

    Store::open(&path).unwrap();

    let database = Database::create(&path).unwrap();

    let transaction = database.begin_write().unwrap();

    transaction
      .open_table(STATISTIC_TO_VALUE)
      .unwrap()
      .remove(Statistic::Schema.key())
      .unwrap();

    transaction.commit().unwrap();

    drop(database);

    assert_eq!(
      Store::open(&path).err().unwrap().to_string(),
      format!(
        "database `{path}` has no schema version: remove it to start over"
      ),
    );
  }
}

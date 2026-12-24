use super::*;

#[cfg_attr(
  not(test),
  expect(dead_code, reason = "no stored shape has changed yet")
)]
pub(crate) enum Migration {
  Additive(&'static str),
  Drop(&'static str, &'static str),
  Effects(&'static str, fn(&mut Value)),
  Events(&'static str, fn(&mut Value)),
}

impl Migration {
  #[cfg(test)]
  pub(crate) fn name(&self) -> &'static str {
    match self {
      Self::Additive(name)
      | Self::Drop(name, _)
      | Self::Effects(name, _)
      | Self::Events(name, _) => name,
    }
  }

  fn rewrite(
    json: &str,
    key: u64,
    table: &str,
    rewrite: fn(&mut Value),
  ) -> Result<Option<String>> {
    let stored = serde_json::from_str::<Value>(json)
      .context(error::MigrateDeserialize { key, table })?;

    let mut value = stored.clone();

    rewrite(&mut value);

    Ok((value != stored).then(|| value.to_string()))
  }

  pub(crate) fn run(&self, transaction: &WriteTransaction) -> Result {
    match self {
      Self::Additive(_) => {}
      Self::Drop(_, table) => {
        transaction.delete_table(TableDefinition::<(), ()>::new(table))?;
      }
      Self::Effects(_, rewrite) => {
        let mut outbox = transaction.open_table(EFFECT_ID_TO_OUTBOX_ENTRY)?;

        let entries = outbox
          .iter()?
          .map(|result| result.map(|(id, entry)| (id.value(), entry.value())))
          .collect::<Result<Vec<(u64, OutboxEntry)>, StorageError>>()?;

        for (id, mut entry) in entries {
          if let Some(effect) = Self::rewrite(
            &entry.effect,
            id,
            EFFECT_ID_TO_OUTBOX_ENTRY.name(),
            *rewrite,
          )? {
            entry.effect = effect;

            outbox.insert(id, entry)?;
          }
        }
      }
      Self::Events(_, rewrite) => {
        let mut events = transaction.open_table(SEQUENCE_NUMBER_TO_EVENT)?;

        let rows = events
          .iter()?
          .map(|result| {
            result.map(|(sequence, value)| {
              let (at, json) = value.value();
              (sequence.value(), at, json.to_owned())
            })
          })
          .collect::<Result<Vec<(u64, i64, String)>, StorageError>>()?;

        for (sequence, at, json) in rows {
          if let Some(json) = Self::rewrite(
            &json,
            sequence,
            SEQUENCE_NUMBER_TO_EVENT.name(),
            *rewrite,
          )? {
            events.insert(sequence, (at, json.as_str()))?;
          }
        }
      }
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    std::{env, fs},
  };

  #[test]
  fn names() {
    let names = migrations::MIGRATIONS
      .iter()
      .map(Migration::name)
      .collect::<Vec<&str>>();

    let mut seen = HashSet::new();

    assert_eq!(
      names
        .iter()
        .copied()
        .filter(|name| !seen.insert(*name))
        .collect::<Vec<&str>>(),
      Vec::<&str>::new(),
    );

    let fixture = Utf8Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("fixtures")
      .join("migrations.txt");

    let blessed = fs::read_to_string(&fixture).unwrap();

    let blessed = blessed.lines().collect::<Vec<&str>>();

    assert!(
      names.starts_with(&blessed),
      "migrations are only ever added after the ones in `{fixture}`\n\
      blessed: {blessed:?}\n\
      actual: {names:?}",
    );

    if env::var_os("MIKAGE_BLESS").is_some() {
      fs::write(&fixture, names.join("\n") + "\n").unwrap();
    } else {
      assert_eq!(names, blessed, "run `just bless` to add the new names");
    }
  }
}

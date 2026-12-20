use super::*;

#[cfg_attr(
  not(test),
  expect(dead_code, reason = "no stored shape has changed yet")
)]
pub(crate) enum Migration {
  Additive,
  Effects(fn(&mut Value)),
  Events(fn(&mut Value)),
}

impl Migration {
  fn rewrite(
    json: &str,
    key: u64,
    table: &str,
    rewrite: fn(&mut Value),
  ) -> Result<String> {
    let mut value = serde_json::from_str::<Value>(json)
      .context(error::MigrateDeserialize { key, table })?;

    rewrite(&mut value);

    Ok(value.to_string())
  }

  pub(crate) fn run(&self, transaction: &WriteTransaction) -> Result {
    match self {
      Self::Additive => {}
      Self::Effects(rewrite) => {
        for definition in
          [EFFECT_ID_TO_OUTBOX_ENTRY, EFFECT_ID_TO_SETTLED_ENTRY]
        {
          let mut table = transaction.open_table(definition)?;

          let entries = table
            .iter()?
            .map(|result| result.map(|(id, entry)| (id.value(), entry.value())))
            .collect::<Result<Vec<(u64, OutboxEntry)>, StorageError>>()?;

          for (id, mut entry) in entries {
            entry.effect =
              Self::rewrite(&entry.effect, id, definition.name(), *rewrite)?;

            table.insert(id, entry)?;
          }
        }
      }
      Self::Events(rewrite) => {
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
          let json = Self::rewrite(
            &json,
            sequence,
            SEQUENCE_NUMBER_TO_EVENT.name(),
            *rewrite,
          )?;

          events.insert(sequence, (at, json.as_str()))?;
        }
      }
    }

    Ok(())
  }
}

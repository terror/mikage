use super::*;

pub(crate) enum Migration {
  Events(fn(&mut Value)),
  #[expect(dead_code, reason = "no table change has needed one yet")]
  Sql(&'static str),
}

impl Migration {
  pub(crate) fn run(&self, transaction: &Transaction) -> Result {
    match self {
      Self::Events(rewrite) => {
        let events = transaction
          .prepare("SELECT sequence, event FROM events ORDER BY sequence")
          .and_then(|mut statement| {
            statement
              .query_map([], |row| {
                Ok((row.get::<_, u64>(0)?, row.get::<_, String>(1)?))
              })?
              .collect::<rusqlite::Result<Vec<(u64, String)>>>()
          })
          .context(error::Migrate)?;

        for (sequence, json) in events {
          let mut event = serde_json::from_str::<Value>(&json)
            .context(error::EventDeserialize { sequence })?;

          rewrite(&mut event);

          transaction
            .execute(
              "UPDATE events SET event = ?1 WHERE sequence = ?2",
              (event.to_string(), sequence),
            )
            .context(error::Migrate)?;
        }

        Ok(())
      }
      Self::Sql(sql) => transaction.execute_batch(sql).context(error::Migrate),
    }
  }
}

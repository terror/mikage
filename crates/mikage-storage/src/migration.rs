use super::*;

pub(crate) enum Migration {
  Additive,
  #[expect(dead_code, reason = "no effect has changed shape yet")]
  Effects(fn(&mut Value)),
  Events(fn(&mut Value)),
  #[expect(dead_code, reason = "no table change has needed one yet")]
  Sql(&'static str),
}

impl Migration {
  fn rewrite(
    transaction: &Transaction,
    path: &Utf8Path,
    version: i64,
    table: &'static str,
    column: &str,
    rewrite: fn(&mut Value),
  ) -> Result {
    let rows = transaction
      .prepare(&format!(
        "SELECT rowid, {column} FROM {table} ORDER BY rowid"
      ))
      .and_then(|mut statement| {
        statement
          .query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
          })?
          .collect::<rusqlite::Result<Vec<(i64, String)>>>()
      })
      .context(error::Migrate { path, version })?;

    for (rowid, json) in rows {
      let mut value = serde_json::from_str::<Value>(&json)
        .context(error::MigrateDeserialize { rowid, table })?;

      rewrite(&mut value);

      transaction
        .execute(
          &format!("UPDATE {table} SET {column} = ?1 WHERE rowid = ?2"),
          (value.to_string(), rowid),
        )
        .context(error::Migrate { path, version })?;
    }

    Ok(())
  }

  pub(crate) fn run(
    &self,
    transaction: &Transaction,
    path: &Utf8Path,
    version: i64,
  ) -> Result {
    match self {
      Self::Additive => Ok(()),
      Self::Effects(rewrite) => {
        Self::rewrite(transaction, path, version, "outbox", "effect", *rewrite)
      }
      Self::Events(rewrite) => {
        Self::rewrite(transaction, path, version, "events", "event", *rewrite)
      }
      Self::Sql(sql) => transaction
        .execute_batch(sql)
        .context(error::Migrate { path, version }),
    }
  }
}

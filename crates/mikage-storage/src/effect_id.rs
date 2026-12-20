use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectId(String);

impl FromSql for EffectId {
  fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
    String::column_result(value).map(Self)
  }
}

impl ToSql for EffectId {
  fn to_sql(&self, assign: Assign) -> rusqlite::Result<()> {
    self.0.to_sql(assign)
  }
}

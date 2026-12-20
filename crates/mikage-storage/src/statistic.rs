use super::*;

#[derive(Clone, Copy)]
pub(crate) enum Statistic {
  Effects = 0,
  Schema = 1,
}

impl Statistic {
  pub(crate) fn get(
    self,
    statistics: &impl ReadableTable<u64, u64>,
  ) -> Result<Option<u64>, StorageError> {
    Ok(statistics.get(self.key())?.map(|value| value.value()))
  }

  pub(crate) fn key(self) -> u64 {
    self as u64
  }
}

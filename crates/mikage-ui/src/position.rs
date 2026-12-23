use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Position {
  pub(crate) column: Option<NonZeroU32>,
  pub(crate) line: NonZeroU32,
}

impl Position {
  pub(crate) fn new(line: u32, column: Option<u32>) -> Option<Self> {
    Some(Self {
      column: column.and_then(NonZeroU32::new),
      line: NonZeroU32::new(line)?,
    })
  }

  pub(crate) fn suffix(self) -> String {
    match self.column {
      Some(column) => format!(":{}:{column}", self.line),
      None => format!(":{}", self.line),
    }
  }
}

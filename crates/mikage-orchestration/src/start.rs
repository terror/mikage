use super::*;

#[derive(Debug, PartialEq)]
#[must_use]
pub(crate) enum Start {
  Busy,
  Leased(Utf8PathBuf),
  Over,
  Stale,
  Started,
  Withdrawn,
}

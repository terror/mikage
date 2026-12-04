use super::*;

pub(crate) trait ResultExt<T> {
  fn accepted(self) -> Result<Option<T>>;
}

impl<T> ResultExt<T> for Result<T, mikage_tmux::Error> {
  fn accepted(self) -> Result<Option<T>> {
    match self {
      Err(mikage_tmux::Error::Command { .. }) => Ok(None),
      result => Ok(Some(result?)),
    }
  }
}

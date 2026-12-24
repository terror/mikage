use super::*;

pub(crate) trait Report<T> {
  fn report(self, action: impl Display) -> Option<T>;
}

impl<T, E: std::error::Error> Report<T> for Result<T, E> {
  fn report(self, action: impl Display) -> Option<T> {
    self
      .inspect_err(|error| {
        eprintln!("error: failed to {action}: {}", ErrorChain(error));
      })
      .ok()
  }
}

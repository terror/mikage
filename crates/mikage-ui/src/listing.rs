#[derive(Debug, PartialEq)]
pub(crate) enum Listing<T> {
  Failed,
  Loading,
  Ready(T),
}

impl<T> Listing<T> {
  pub(crate) fn ready(&self) -> Option<&T> {
    match self {
      Self::Failed | Self::Loading => None,
      Self::Ready(value) => Some(value),
    }
  }
}

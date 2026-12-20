use super::*;

pub(crate) trait Boxed<T> {
  fn boxed_error(self) -> Result<T, BoxError>;
}

impl<T, E: Into<BoxError>> Boxed<T> for Result<T, E> {
  fn boxed_error(self) -> Result<T, BoxError> {
    self.map_err(Into::into)
  }
}

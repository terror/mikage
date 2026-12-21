use super::*;

#[derive(Debug)]
pub struct GitError(gix::Error);

impl Display for GitError {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (i, error) in self
      .0
      .iter_errors()
      .filter(|error| !error.is::<gix::Error>())
      .enumerate()
    {
      if i > 0 {
        write!(f, ": ")?;
      }

      write!(f, "{error}")?;
    }

    Ok(())
  }
}

impl std::error::Error for GitError {}

impl From<gix::Error> for GitError {
  fn from(error: gix::Error) -> Self {
    Self(error)
  }
}

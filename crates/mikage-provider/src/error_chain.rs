use super::*;

pub struct ErrorChain<'a>(pub &'a dyn std::error::Error);

impl Display for ErrorChain<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (i, error) in
      std::iter::successors(Some(self.0), |error| error.source()).enumerate()
    {
      if i > 0 {
        write!(f, ": ")?;
      }

      write!(f, "{error}")?;
    }

    Ok(())
  }
}

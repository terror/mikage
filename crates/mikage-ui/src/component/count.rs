use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Count<'a> {
  pub(crate) many: &'a str,
  pub(crate) n: usize,
  pub(crate) one: &'a str,
}

impl<'a> Count<'a> {
  pub(crate) fn new(n: usize, one: &'a str, many: &'a str) -> Self {
    Self { many, n, one }
  }
}

impl Display for Count<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    if self.n == 1 {
      write!(f, "1 {}", self.one)
    } else {
      write!(f, "{} {}", self.n, self.many)
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    #[track_caller]
    fn case(n: usize, expected: &str) {
      assert_eq!(Count::new(n, "foo", "bars").to_string(), expected);
    }

    case(0, "0 bars");
    case(1, "1 foo");
    case(2, "2 bars");
  }
}

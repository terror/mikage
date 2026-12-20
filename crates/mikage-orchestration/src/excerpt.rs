use super::*;

pub(crate) struct Excerpt<'a>(pub(crate) &'a str, pub(crate) usize);

impl Display for Excerpt<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let Self(text, max) = *self;

    let length = text.chars().count();

    if length <= max {
      return write!(f, "{text}");
    }

    let head = text.chars().take(max / 2).collect::<String>();

    let tail = text.chars().skip(length - max / 2).collect::<String>();

    write!(f, "{head}\n[truncated]\n{tail}")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    #[track_caller]
    fn case(text: &str, max: usize, expected: &str) {
      assert_eq!(Excerpt(text, max).to_string(), expected);
    }

    case("foo", 3, "foo");
    case("fooé", 4, "fooé");
    case("foobar", 4, "fo\n[truncated]\nar");
    case("foobar", 5, "fo\n[truncated]\nar");
  }
}

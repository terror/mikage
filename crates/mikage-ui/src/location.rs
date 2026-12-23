use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Location<'a> {
  pub(crate) path: &'a str,
  pub(crate) position: Option<Position>,
}

impl<'a> Location<'a> {
  const SCHEME: &'static str = "file://";

  fn fragment(fragment: &str) -> Option<Position> {
    let start = fragment.split('-').next()?;

    let start = start.strip_prefix(['L', 'l'])?;

    let (line, column) = match start.split_once(['C', 'c']) {
      Some((line, column)) => (line, Some(Self::number(column)?)),
      None => (start, None),
    };

    Position::new(Self::number(line)?, column)
  }

  fn number(digits: &str) -> Option<u32> {
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
      .then(|| digits.parse::<u32>().unwrap_or(u32::MAX))
  }

  pub(crate) fn parse(url: &'a str) -> Option<Self> {
    let rest = url.strip_prefix(Self::SCHEME).unwrap_or(url);

    let (rest, fragment) = match rest.split_once('#') {
      Some((rest, fragment)) => (rest, Some(fragment)),
      None => (rest, None),
    };

    let (path, position) = match rest.split_once(':') {
      Some((path, suffix)) => {
        let (line, column) = Self::suffix(suffix)?;

        (path, Position::new(line, column))
      }
      None => (rest, fragment.and_then(Self::fragment)),
    };

    (!path.is_empty()).then_some(Self { path, position })
  }

  fn suffix(suffix: &str) -> Option<(u32, Option<u32>)> {
    if let Some((line, column)) = suffix.split_once(':') {
      return Some((Self::number(line)?, Some(Self::number(column)?)));
    }

    if let Some((line, end)) = suffix.split_once('-') {
      Self::number(end)?;

      return Some((Self::number(line)?, None));
    }

    Some((Self::number(suffix)?, None))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse() {
    #[track_caller]
    fn case(url: &str, expected: Option<(&str, u32, Option<u32>)>) {
      assert_eq!(
        Location::parse(url),
        expected.map(|(path, line, column)| Location {
          path,
          position: Position::new(line, column),
        }),
      );
    }

    case("foo/bar.rs", Some(("foo/bar.rs", 0, None)));
    case("foo.rs:12", Some(("foo.rs", 12, None)));
    case("foo.rs:12:3", Some(("foo.rs", 12, Some(3))));
    case("foo.rs:12-20", Some(("foo.rs", 12, None)));
    case("foo.rs:0", Some(("foo.rs", 0, None)));
    case("foo.rs:12:0", Some(("foo.rs", 12, None)));
    case("file:///foo.rs#L12", Some(("/foo.rs", 12, None)));
    case("file:///foo.rs#L12C3", Some(("/foo.rs", 12, Some(3))));
    case("/foo.rs#l12c3-L14C2", Some(("/foo.rs", 12, Some(3))));
    case("/foo.rs:7#L12", Some(("/foo.rs", 7, None)));
    case("/foo.rs#bar", Some(("/foo.rs", 0, None)));
    case("foo.rs:12:3:4", None);
    case("foo.rs:bar", None);
    case("foo.rs:12-", None);
    case("https://foo.com/bar", None);
    case("#L12", None);
    case("", None);
  }
}

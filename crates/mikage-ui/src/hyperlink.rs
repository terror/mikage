#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Hyperlink {
  pub(crate) end: usize,
  pub(crate) start: usize,
  pub(crate) target: String,
}

impl Hyperlink {
  const FILE_SCHEME: &str = "file://";

  const PATH_PUNCTUATION: &str = "._-/~+@";

  const SCHEMES: [&str; 2] = ["http://", "https://"];

  const SEPARATORS: &str = "\"'`<>()[]{}|";

  const TRAILING_PUNCTUATION: [char; 6] = ['.', ',', ';', ':', '!', '?'];

  pub(crate) fn detect(line: &str) -> Vec<Self> {
    let mut links = Vec::new();

    let mut start = 0;

    for token in line.split(Self::separator) {
      let target = token.trim_end_matches(Self::TRAILING_PUNCTUATION);

      if Self::url(target) || Self::path(target) {
        links.push(Self {
          end: start + target.chars().count(),
          start,
          target: target.to_owned(),
        });
      }

      start += token.chars().count() + 1;
    }

    links
  }

  fn path(token: &str) -> bool {
    let body = token.strip_prefix(Self::FILE_SCHEME).unwrap_or(token);

    let (body, position) = match body.split_once(':') {
      Some((body, position))
        if position.split(':').all(|part| {
          !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
        }) =>
      {
        (body, true)
      }
      Some(_) => return false,
      None => (body, false),
    };

    body.chars().any(|c| c.is_ascii_alphanumeric())
      && body
        .chars()
        .all(|c| c.is_alphanumeric() || Self::PATH_PUNCTUATION.contains(c))
      && !body.starts_with("//")
      && (body.contains('/') || (position && body.contains('.')))
  }

  pub(crate) fn separator(c: char) -> bool {
    c.is_whitespace() || Self::SEPARATORS.contains(c)
  }

  pub(crate) fn url(target: &str) -> bool {
    Self::SCHEMES.iter().any(|scheme| {
      target
        .strip_prefix(scheme)
        .is_some_and(|rest| rest.chars().any(char::is_alphanumeric))
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn detect() {
    #[track_caller]
    fn case(line: &str, expected: &[(usize, usize, &str)]) {
      assert_eq!(
        Hyperlink::detect(line),
        expected
          .iter()
          .map(|(start, end, target)| Hyperlink {
            end: *end,
            start: *start,
            target: (*target).into(),
          })
          .collect::<Vec<Hyperlink>>(),
      );
    }

    case(
      "foo https://bar.com/baz.",
      &[(4, 23, "https://bar.com/baz")],
    );
    case("(http://foo)", &[(1, 11, "http://foo")]);
    case("http:// https://", &[]);
    case("  --> foo/bar.rs:12:3:", &[(6, 21, "foo/bar.rs:12:3")]);
    case("foo.rs:7 foo.rs bar:baz", &[(0, 8, "foo.rs:7")]);
    case("file:///foo/bar", &[(0, 15, "file:///foo/bar")]);
    case("//foo / 3:4 ./", &[]);
    case("foo/bar:baz foo/bar:1a", &[]);
    case("é/foo", &[(0, 5, "é/foo")]);
  }
}

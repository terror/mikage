use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchPrefix(String);

impl BranchPrefix {
  pub const DEFAULT: &str = "mikage";

  const ID: usize = 8;

  const LENGTH: usize = 64;

  const SLUG: usize = 40;

  #[must_use]
  pub fn name(
    &self,
    title: &str,
    thread: ThreadId,
    taken: impl Fn(&str) -> bool,
  ) -> String {
    let slug = Self::slug(title);

    let id = thread.to_string();

    let name = if slug.is_empty() {
      &id[id.len() - Self::ID..]
    } else {
      &slug
    };

    let stem = if self.0.is_empty() {
      name.to_owned()
    } else {
      format!("{}/{name}", self.0)
    };

    (1..=u32::MAX)
      .map(|n| match n {
        1 => stem.clone(),
        n => format!("{stem}-{n}"),
      })
      .find(|name| !taken(name))
      .unwrap_or(stem)
  }

  fn slug(title: &str) -> String {
    let words = title
      .chars()
      .filter(|c| !matches!(c, '"' | '\'' | '`' | '’'))
      .map(|c| {
        if c.is_ascii_alphanumeric() {
          c.to_ascii_lowercase()
        } else {
          ' '
        }
      })
      .collect::<String>();

    let slug = words.split_whitespace().collect::<Vec<&str>>().join("-");

    if slug.len() <= Self::SLUG {
      return slug;
    }

    let head = &slug[..=Self::SLUG];

    let head = head.rsplit_once('-').map_or(head, |(head, _)| head);

    head[..head.len().min(Self::SLUG)].into()
  }
}

impl Default for BranchPrefix {
  fn default() -> Self {
    Self(Self::DEFAULT.into())
  }
}

impl Display for BranchPrefix {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl FromStr for BranchPrefix {
  type Err = BranchPrefixError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let prefix = s.strip_suffix('/').unwrap_or(s);

    ensure! {
      s.len() <= Self::LENGTH
        && !s.starts_with(['-', '/'])
        && !prefix.ends_with('/')
        && !prefix.contains("//")
        && prefix
          .chars()
          .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '/' | '_')),
      branch_prefix_error::Invalid { prefix: s },
    }

    Ok(Self(prefix.into()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Option<&str>) {
      assert_eq!(
        s.parse::<BranchPrefix>().map_err(|error| error.to_string()),
        match expected {
          Some(prefix) => Ok(BranchPrefix(prefix.into())),
          None => Err(format!("invalid branch prefix `{s}`")),
        },
      );
    }

    case("", Some(""));
    case("foo", Some("foo"));
    case("foo/", Some("foo"));
    case("Foo_0/bar-", Some("Foo_0/bar-"));
    case(&"a".repeat(64), Some(&"a".repeat(64)));
    case(&"a".repeat(65), None);
    case("/", None);
    case("/foo", None);
    case("-foo", None);
    case("foo//", None);
    case("foo//bar", None);
    case("foo bar", None);
    case("foo.", None);
    case("foo@{", None);
    case("é", None);
  }

  #[test]
  fn name() {
    #[track_caller]
    fn case(prefix: &str, title: &str, taken: &[&str], expected: &str) {
      assert_eq!(
        prefix.parse::<BranchPrefix>().unwrap().name(
          title,
          "01234567-89ab-7def-8123-456789abcdef".parse().unwrap(),
          |name| taken.contains(&name),
        ),
        expected,
      );
    }

    case("foo", "Bar baz", &[], "foo/bar-baz");
    case("foo/", "Bar baz", &[], "foo/bar-baz");
    case("", "Bar baz", &[], "bar-baz");
    case(
      "foo",
      "  Don't `bar`_BAZ/qux 2!  ",
      &[],
      "foo/dont-bar-baz-qux-2",
    );
    case("foo", "bär", &[], "foo/b-r");
    case("foo", "", &[], "foo/89abcdef");
    case("", "搜索", &[], "89abcdef");
    case("foo", "bar", &["foo/bar"], "foo/bar-2");
    case("foo", "bar", &["foo/bar", "foo/bar-2"], "foo/bar-3");
    case("foo", "", &["foo/89abcdef"], "foo/89abcdef-2");
    case("", &"a".repeat(41), &[], &"a".repeat(40));
    case(
      "",
      &format!("{} {} c", "a".repeat(20), "b".repeat(19)),
      &[],
      &format!("{}-{}", "a".repeat(20), "b".repeat(19)),
    );
    case(
      "",
      &format!("{} {}", "a".repeat(20), "b".repeat(20)),
      &[],
      &"a".repeat(20),
    );
  }
}

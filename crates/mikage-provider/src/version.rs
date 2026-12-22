use super::*;

#[derive(Clone, Debug)]
pub struct Version(Vec<u64>);

impl Eq for Version {}

impl FromStr for Version {
  type Err = VersionError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let start = s
      .find(|c: char| c.is_ascii_digit())
      .context(version_error::Version { version: s })?;

    let rest = &s[start..];

    let end = rest
      .find(|c: char| !c.is_ascii_digit() && c != '.')
      .unwrap_or(rest.len());

    rest[..end]
      .trim_end_matches('.')
      .split('.')
      .map(|component| {
        component
          .parse::<u64>()
          .ok()
          .context(version_error::Version { version: s })
      })
      .collect::<Result<Vec<u64>, VersionError>>()
      .map(Self)
  }
}

impl Ord for Version {
  fn cmp(&self, other: &Self) -> Ordering {
    (0..self.0.len().max(other.0.len()))
      .map(|i| {
        self
          .0
          .get(i)
          .copied()
          .unwrap_or_default()
          .cmp(&other.0.get(i).copied().unwrap_or_default())
      })
      .find(|ordering| ordering.is_ne())
      .unwrap_or(Ordering::Equal)
  }
}

impl PartialEq for Version {
  fn eq(&self, other: &Self) -> bool {
    self.cmp(other).is_eq()
  }
}

impl PartialOrd for Version {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Result<&[u64], &str>) {
      assert_eq!(
        s.parse::<Version>()
          .map(|version| version.0)
          .map_err(|error| error.to_string()),
        expected.map(<[u64]>::to_vec).map_err(str::to_owned),
      );
    }

    case("1", Ok(&[1]));
    case("1.2.3", Ok(&[1, 2, 3]));
    case("foo 1.2.3-bar", Ok(&[1, 2, 3]));
    case("v2026.05.09", Ok(&[2026, 5, 9]));
    case("1.2.", Ok(&[1, 2]));
    case("foo", Err("invalid version `foo`"));
  }

  #[test]
  fn ord() {
    #[track_caller]
    fn case(a: &str, b: &str, expected: Ordering) {
      let a = a.parse::<Version>().unwrap();

      let b = b.parse::<Version>().unwrap();

      assert_eq!(a.partial_cmp(&b), Some(expected));

      assert_eq!(a == b, expected.is_eq());
    }

    case("1.2", "1.2.0", Ordering::Equal);
    case("1.2.1", "1.2", Ordering::Greater);
    case("1.10", "1.9", Ordering::Greater);
    case("0.9", "1", Ordering::Less);
  }
}

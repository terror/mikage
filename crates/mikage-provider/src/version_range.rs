use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(try_from = "String")]
pub struct VersionRange(Vec<(Ordering, bool, Version)>);

impl VersionRange {
  #[must_use]
  pub fn contains(&self, version: &Version) -> bool {
    self.0.iter().all(|(ordering, equal, bound)| {
      let actual = version.cmp(bound);
      actual == *ordering || (*equal && actual.is_eq())
    })
  }
}

impl FromStr for VersionRange {
  type Err = VersionError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    s.split(',')
      .map(|comparator| {
        let comparator = comparator.trim();

        let (ordering, equal, version) = [
          (">=", Ordering::Greater, true),
          ("<=", Ordering::Less, true),
          (">", Ordering::Greater, false),
          ("<", Ordering::Less, false),
          ("=", Ordering::Equal, true),
        ]
        .into_iter()
        .find_map(|(operator, ordering, equal)| {
          comparator
            .strip_prefix(operator)
            .map(|version| (ordering, equal, version.trim()))
        })
        .context(version_error::VersionRange { range: s })?;

        ensure! {
          version.starts_with(|c: char| c.is_ascii_digit()),
          version_error::VersionRange { range: s },
        }

        Ok((ordering, equal, version.parse::<Version>()?))
      })
      .collect::<Result<Vec<(Ordering, bool, Version)>, VersionError>>()
      .map(Self)
  }
}

impl TryFrom<String> for VersionRange {
  type Error = VersionError;

  fn try_from(s: String) -> Result<Self, Self::Error> {
    s.parse()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn contains() {
    #[track_caller]
    fn case(range: &str, version: &str, expected: bool) {
      assert_eq!(
        range
          .parse::<VersionRange>()
          .unwrap()
          .contains(&version.parse().unwrap()),
        expected,
        "{range} {version}",
      );
    }

    case("<1.2", "1.1.9", true);
    case("<1.2", "1.2", false);
    case("<=1.2", "1.2.0", true);
    case("<=1.2", "1.2.1", false);
    case(">1.2", "1.2", false);
    case(">1.2", "1.2.1", true);
    case(">=1.2", "1.2", true);
    case(">=1.2", "1.1", false);
    case("=1.2", "1.2.0", true);
    case("=1.2", "1.3", false);
    case(">=1.14.19, <2", "1.20", true);
    case(">=1.14.19, <2", "2.0.1", false);
  }

  #[test]
  fn from_str_error() {
    #[track_caller]
    fn case(range: &str) {
      assert_eq!(
        range.parse::<VersionRange>().unwrap_err().to_string(),
        format!("invalid version range `{range}`"),
      );
    }

    case("1.2");
    case("<foo");
    case(">=1, ~2");
  }
}

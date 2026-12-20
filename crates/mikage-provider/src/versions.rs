use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Versions {
  pub broken: Option<VersionRange>,
  pub limited: Option<VersionRange>,
  pub unsupported: Option<VersionRange>,
}

impl Versions {
  #[must_use]
  pub fn support(&self, version: Option<&str>) -> Option<Support> {
    if *self == Self::default() {
      return None;
    }

    let version = version?.parse::<Version>().ok()?;

    [
      (Support::Broken, &self.broken),
      (Support::Unsupported, &self.unsupported),
      (Support::Limited, &self.limited),
    ]
    .into_iter()
    .find(|(_, range)| {
      range.as_ref().is_some_and(|range| range.contains(&version))
    })
    .map_or(Some(Support::Supported), |(support, _)| Some(support))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn support() {
    #[track_caller]
    fn case(version: Option<&str>, expected: Option<Support>) {
      assert_eq!(
        Versions {
          broken: Some("<1".parse().unwrap()),
          limited: Some(">=1, <2".parse().unwrap()),
          unsupported: Some(">=1.5, <1.6".parse().unwrap()),
        }
        .support(version),
        expected,
      );
    }

    case(None, None);
    case(Some("foo"), None);
    case(Some("0.9"), Some(Support::Broken));
    case(Some("1.5.1"), Some(Support::Unsupported));
    case(Some("1.2"), Some(Support::Limited));
    case(Some("2.0"), Some(Support::Supported));

    assert_eq!(Versions::default().support(Some("1.0")), None);
  }
}

use super::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Version([u64; 3]);

impl Version {
  pub(crate) const RELEASES: &str = "https://github.com/terror/mikage/releases";

  pub(crate) fn next(self) -> Self {
    let [major, minor, _] = self.0;

    Self([major, minor + 1, 0])
  }

  pub(crate) fn release(self) -> String {
    format!("{}/tag/{self}", Self::RELEASES)
  }

  pub(crate) fn running() -> Self {
    Self(
      [
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH"),
      ]
      .map(|part| part.parse().unwrap_or_default()),
    )
  }
}

impl<'de> Deserialize<'de> for Version {
  fn deserialize<D: Deserializer<'de>>(
    deserializer: D,
  ) -> std::result::Result<Self, D::Error> {
    String::deserialize(deserializer)?
      .parse()
      .map_err(serde::de::Error::custom)
  }
}

impl Display for Version {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let [major, minor, patch] = self.0;

    write!(f, "{major}.{minor}.{patch}")
  }
}

impl std::str::FromStr for Version {
  type Err = String;

  fn from_str(text: &str) -> std::result::Result<Self, Self::Err> {
    let parts = text
      .split('.')
      .map(|part| {
        part
          .bytes()
          .all(|byte| byte.is_ascii_digit())
          .then(|| part.parse::<u64>().ok())
          .flatten()
      })
      .collect::<Option<Vec<u64>>>();

    parts
      .and_then(|parts| <[u64; 3]>::try_from(parts).ok())
      .map(Self)
      .ok_or_else(|| format!("`{text}` is not a version like `1.2.3`"))
  }
}

impl Serialize for Version {
  fn serialize<S: Serializer>(
    &self,
    serializer: S,
  ) -> std::result::Result<S::Ok, S::Error> {
    serializer.collect_str(self)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse() {
    #[track_caller]
    fn case(text: &str, expected: std::result::Result<&str, &str>) {
      assert_eq!(
        text.parse::<Version>().map(|version| version.to_string()),
        expected.map(Into::into).map_err(Into::into),
      );
    }

    case("1.2.3", Ok("1.2.3"));
    case("1.2", Err("`1.2` is not a version like `1.2.3`"));
    case("1.2.3.4", Err("`1.2.3.4` is not a version like `1.2.3`"));
    case("1.2.+3", Err("`1.2.+3` is not a version like `1.2.3`"));
    case("foo", Err("`foo` is not a version like `1.2.3`"));

    assert!("1.10.0".parse::<Version>() > "1.9.9".parse::<Version>());

    assert_eq!(
      "1.2.3".parse::<Version>().unwrap().next().release(),
      "https://github.com/terror/mikage/releases/tag/1.3.0",
    );
  }
}

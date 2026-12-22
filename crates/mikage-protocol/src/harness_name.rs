use super::*;

#[derive(
  Clone,
  Debug,
  DeserializeFromStr,
  Eq,
  Ord,
  PartialEq,
  PartialOrd,
  SerializeDisplay,
)]
pub struct HarnessName(String);

impl HarnessName {
  #[must_use]
  pub fn default_harness() -> Self {
    Settings::HARNESS.parse().unwrap()
  }
}

impl Display for HarnessName {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl FromStr for HarnessName {
  type Err = HarnessNameError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    ensure! {
      s.split('-').all(|word| {
        !word.is_empty()
          && word
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
      }),
      harness_name_error::Invalid { name: s },
    }

    Ok(Self(s.into()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, valid: bool) {
      assert_eq!(
        s.parse::<HarnessName>().map_err(|error| error.to_string()),
        if valid {
          Ok(HarnessName(s.into()))
        } else {
          Err(format!("invalid harness name `{s}`"))
        },
      );
    }

    case("foo", true);
    case("foo-bar", true);
    case("foo0", true);
    case("0", true);
    case("", false);
    case("-foo", false);
    case("foo-", false);
    case("foo--bar", false);
    case("Foo", false);
    case("foo bar", false);
  }
}

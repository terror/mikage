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
pub enum SettingKey {
  Harness,
  Option {
    harness: HarnessName,
    option: String,
  },
  Reprobe,
}

impl SettingKey {
  #[must_use]
  pub fn definition(&self) -> &'static Definition {
    match self {
      Self::Harness => &Definition::HARNESS,
      Self::Option { .. } => &Definition::OPTION,
      Self::Reprobe => &Definition::REPROBE,
    }
  }

  #[must_use]
  pub fn value(&self, raw: &str) -> SettingValue {
    self.definition().kind.value(raw)
  }
}

impl Display for SettingKey {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Harness => write!(f, "thread.harness"),
      Self::Option { harness, option } => {
        write!(f, "harness.{harness}.option.{option}")
      }
      Self::Reprobe => write!(f, "harness.reprobe"),
    }
  }
}

impl FromStr for SettingKey {
  type Err = SettingKeyError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "harness.reprobe" => Ok(Self::Reprobe),
      "thread.harness" => Ok(Self::Harness),
      _ => s
        .strip_prefix("harness.")
        .and_then(|rest| rest.split_once(".option."))
        .filter(|(_, option)| !option.is_empty())
        .and_then(|(harness, option)| {
          Some(Self::Option {
            harness: harness.parse().ok()?,
            option: option.into(),
          })
        })
        .context(setting_key_error::Unknown { key: s }),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Option<SettingKey>) {
      assert_eq!(s.parse::<SettingKey>().ok(), expected);

      if let Some(expected) = expected {
        assert_eq!(expected.to_string(), s);
      }
    }

    case("thread.harness", Some(SettingKey::Harness));
    case("harness.reprobe", Some(SettingKey::Reprobe));
    case(
      "harness.foo.option.bar.baz",
      Some(SettingKey::Option {
        harness: "foo".parse().unwrap(),
        option: "bar.baz".into(),
      }),
    );
    case("harness.foo.option.", None);
    case("harness.Foo.option.bar", None);
    case("harness.foo.bar", None);
    case("foo", None);

    assert_eq!(
      "foo".parse::<SettingKey>().unwrap_err().to_string(),
      "unknown setting `foo`",
    );
  }
}

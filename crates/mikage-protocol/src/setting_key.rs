use super::*;

#[derive(
  Clone,
  Debug,
  DeserializeFromStr,
  EnumDiscriminants,
  Eq,
  Ord,
  PartialEq,
  PartialOrd,
  SerializeDisplay,
)]
#[strum_discriminants(name(SettingKind), derive(EnumIter))]
pub enum SettingKey {
  Harness,
  Option {
    harness: HarnessName,
    option: String,
  },
  Reprobe,
  Summaries,
  TextHarness,
  TextModel {
    harness: HarnessName,
  },
  Titles,
}

impl SettingKey {
  #[must_use]
  pub fn definition(&self) -> &'static Definition {
    SettingKind::from(self).definition()
  }

  #[must_use]
  pub(crate) fn unit(kind: SettingKind) -> Option<Self> {
    match kind {
      SettingKind::Harness => Some(Self::Harness),
      SettingKind::Option | SettingKind::TextModel => None,
      SettingKind::Reprobe => Some(Self::Reprobe),
      SettingKind::Summaries => Some(Self::Summaries),
      SettingKind::TextHarness => Some(Self::TextHarness),
      SettingKind::Titles => Some(Self::Titles),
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
      Self::Option { harness, option } => {
        write!(f, "harness.{harness}.option.{option}")
      }
      Self::TextModel { harness } => write!(f, "harness.{harness}.text-model"),
      _ => write!(f, "{}", self.definition().key),
    }
  }
}

impl FromStr for SettingKey {
  type Err = SettingKeyError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    SettingKind::iter()
      .filter(|kind| kind.definition().key == s)
      .find_map(Self::unit)
      .or_else(|| {
        let (harness, option) = s
          .strip_prefix("harness.")?
          .split_once(".option.")
          .filter(|(_, option)| !option.is_empty())?;

        Some(Self::Option {
          harness: harness.parse().ok()?,
          option: option.into(),
        })
      })
      .or_else(|| {
        Some(Self::TextModel {
          harness: s
            .strip_prefix("harness.")?
            .strip_suffix(".text-model")?
            .parse()
            .ok()?,
        })
      })
      .context(setting_key_error::Unknown { key: s })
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
    case("text.harness", Some(SettingKey::TextHarness));
    case("text.summaries", Some(SettingKey::Summaries));
    case("text.titles", Some(SettingKey::Titles));
    case(
      "harness.foo.text-model",
      Some(SettingKey::TextModel {
        harness: "foo".parse().unwrap(),
      }),
    );
    case("harness.Foo.text-model", None);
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

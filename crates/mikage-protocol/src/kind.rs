use super::*;

#[derive(Clone, Copy, Debug, Eq, IntoStaticStr, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum Kind {
  Harness,
  Minutes,
  Text,
}

impl Kind {
  #[must_use]
  pub fn accepts(self, value: &SettingValue) -> bool {
    match (self, value) {
      (Self::Harness, SettingValue::Text(text)) => {
        text.parse::<HarnessName>().is_ok()
      }
      (Self::Minutes, SettingValue::Integer(minutes)) => {
        u32::try_from(*minutes).is_ok_and(|minutes| minutes > 0)
      }
      (Self::Text, SettingValue::Text(text)) => !text.is_empty(),
      _ => false,
    }
  }

  #[must_use]
  pub fn value(self, raw: &str) -> SettingValue {
    match self {
      Self::Harness | Self::Text => raw.into(),
      Self::Minutes => raw
        .parse()
        .map_or_else(|_| raw.into(), SettingValue::Integer),
    }
  }
}

impl Display for Kind {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Harness => write!(f, "a harness name"),
      Self::Minutes => write!(f, "a whole number of minutes from 1"),
      Self::Text => write!(f, "text that is not empty"),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn accepts() {
    #[track_caller]
    fn case(kind: Kind, raw: &str, expected: bool) {
      assert_eq!(kind.accepts(&kind.value(raw)), expected);
    }

    case(Kind::Harness, "foo", true);
    case(Kind::Harness, "Foo", false);
    case(Kind::Minutes, "1", true);
    case(Kind::Minutes, "4294967295", true);
    case(Kind::Minutes, "0", false);
    case(Kind::Minutes, "4294967296", false);
    case(Kind::Minutes, "foo", false);
    case(Kind::Text, "foo", true);
    case(Kind::Text, "", false);
  }
}

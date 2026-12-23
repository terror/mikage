use super::*;

#[derive(Clone, Copy, Debug, Eq, IntoStaticStr, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum Kind {
  Bool,
  BranchPrefix,
  Cleanup,
  Days,
  Harness,
  Keep,
  List,
  Minutes,
  Secret,
  Text,
  Url,
  Variable,
}

impl Kind {
  pub const DAYS: u64 = 3650;

  pub const OFF: &str = "off";

  #[must_use]
  pub fn accepts(self, value: &SettingValue) -> bool {
    match (self, value) {
      (Self::BranchPrefix, SettingValue::Text(text)) => {
        text.parse::<BranchPrefix>().is_ok()
      }
      (Self::Cleanup, SettingValue::Text(text)) => {
        matches!(text.as_str(), "custom" | "off")
      }
      (Self::Days, SettingValue::Integer(days)) => {
        (1..=Self::DAYS).contains(days)
      }
      (Self::Days, SettingValue::Text(text)) => text == Self::OFF,
      (Self::Keep, SettingValue::Text(text)) => Keep::find(text).is_some(),
      (Self::Harness, SettingValue::Text(text)) => {
        text.parse::<HarnessName>().is_ok()
      }
      (Self::Bool, SettingValue::Bool(_))
      | (Self::List, SettingValue::List(_))
      | (Self::Secret, SettingValue::Bool(true))
      | (Self::Variable, SettingValue::Text(_)) => true,
      (Self::Minutes, SettingValue::Integer(minutes)) => {
        u32::try_from(*minutes).is_ok_and(|minutes| minutes > 0)
      }
      (Self::Text, SettingValue::Text(text)) => !text.is_empty(),
      (Self::Url, SettingValue::Text(text)) => text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .is_some_and(|rest| {
          !rest.is_empty()
            && !rest.chars().any(|c| c.is_whitespace() || c.is_control())
        }),
      _ => false,
    }
  }

  #[must_use]
  pub fn value(self, raw: &str) -> SettingValue {
    match self {
      Self::Bool => raw.parse().map_or_else(|_| raw.into(), SettingValue::Bool),
      Self::BranchPrefix => raw
        .parse::<BranchPrefix>()
        .map_or_else(|_| raw.into(), |prefix| prefix.to_string().into()),
      Self::Cleanup
      | Self::Harness
      | Self::Keep
      | Self::Secret
      | Self::Text
      | Self::Url
      | Self::Variable => raw.into(),
      Self::List => serde_json::from_str::<Vec<String>>(raw)
        .map_or_else(|_| raw.into(), SettingValue::List),
      Self::Days | Self::Minutes => raw
        .parse()
        .map_or_else(|_| raw.into(), SettingValue::Integer),
    }
  }
}

impl Display for Kind {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Bool => write!(f, "true or false"),
      Self::BranchPrefix => write!(
        f,
        "at most 64 letters, digits, `-`, `_` and `/`, not starting with \
         `-` or `/` and without `//`",
      ),
      Self::Cleanup => write!(f, "`off` or `custom`"),
      Self::Days => write!(f, "`off` or a whole number of days from 1 to 3650"),
      Self::Harness => write!(f, "a harness name"),
      Self::Keep => write!(f, "`uncommitted`, `tracked` or `any`"),
      Self::List => write!(f, "a JSON array of strings"),
      Self::Minutes => write!(f, "a whole number of minutes from 1"),
      Self::Secret => write!(f, "a secret value, kept out of the event log"),
      Self::Text => write!(f, "text that is not empty"),
      Self::Url => write!(f, "an `http://` or `https://` URL"),
      Self::Variable => write!(f, "text"),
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

    case(Kind::Bool, "true", true);
    case(Kind::Bool, "false", true);
    case(Kind::Bool, "foo", false);
    case(Kind::BranchPrefix, "", true);
    case(Kind::BranchPrefix, "foo/", true);
    case(Kind::BranchPrefix, "/foo", false);
    case(Kind::Cleanup, "custom", true);
    case(Kind::Cleanup, "off", true);
    case(Kind::Cleanup, "inherit", false);
    case(Kind::Days, "1", true);
    case(Kind::Days, "3650", true);
    case(Kind::Days, "0", false);
    case(Kind::Days, "3651", false);
    case(Kind::Days, "off", true);
    case(Kind::Days, "foo", false);
    case(Kind::Harness, "foo", true);
    case(Kind::Harness, "Foo", false);
    case(Kind::Keep, "any", true);
    case(Kind::Keep, "tracked", true);
    case(Kind::Keep, "uncommitted", true);
    case(Kind::Keep, "foo", false);
    case(Kind::List, r#"["foo", ""]"#, true);
    case(Kind::List, "[]", true);
    case(Kind::List, "foo", false);
    case(Kind::Minutes, "1", true);
    case(Kind::Minutes, "4294967295", true);
    case(Kind::Minutes, "0", false);
    case(Kind::Minutes, "4294967296", false);
    case(Kind::Minutes, "foo", false);
    case(Kind::Text, "foo", true);
    case(Kind::Text, "", false);
    case(Kind::Url, "https://foo/bar", true);
    case(Kind::Url, "http://foo", true);
    case(Kind::Url, "https://", false);
    case(Kind::Url, "https://foo bar", false);
    case(Kind::Url, "foo://bar", false);
    case(Kind::Variable, "", true);

    assert!(Kind::Secret.accepts(&SettingValue::Bool(true)));
    assert!(!Kind::Secret.accepts(&Kind::Secret.value("foo")));

    assert_eq!(Kind::BranchPrefix.value("foo/"), "foo".to_owned().into());
  }
}

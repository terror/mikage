use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SettingValue {
  Bool(bool),
  Integer(u64),
  Text(String),
}

impl SettingValue {
  #[must_use]
  pub fn bool(&self) -> Option<bool> {
    match self {
      Self::Bool(bool) => Some(*bool),
      Self::Integer(_) | Self::Text(_) => None,
    }
  }

  #[must_use]
  pub fn integer(&self) -> Option<u64> {
    match self {
      Self::Integer(integer) => Some(*integer),
      Self::Bool(_) | Self::Text(_) => None,
    }
  }

  #[must_use]
  pub fn text(&self) -> Option<&str> {
    match self {
      Self::Bool(_) | Self::Integer(_) => None,
      Self::Text(text) => Some(text),
    }
  }
}

impl Display for SettingValue {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Bool(bool) => write!(f, "{bool}"),
      Self::Integer(integer) => write!(f, "{integer}"),
      Self::Text(text) => write!(f, "{text}"),
    }
  }
}

impl From<&str> for SettingValue {
  fn from(text: &str) -> Self {
    Self::Text(text.into())
  }
}

impl From<String> for SettingValue {
  fn from(text: String) -> Self {
    Self::Text(text)
  }
}

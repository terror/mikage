use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SettingValue {
  Bool(bool),
  Integer(u64),
  List(Vec<String>),
  Text(String),
}

impl SettingValue {
  #[must_use]
  pub fn bool(&self) -> Option<bool> {
    match self {
      Self::Bool(bool) => Some(*bool),
      Self::Integer(_) | Self::List(_) | Self::Text(_) => None,
    }
  }

  #[must_use]
  pub fn integer(&self) -> Option<u64> {
    match self {
      Self::Integer(integer) => Some(*integer),
      Self::Bool(_) | Self::List(_) | Self::Text(_) => None,
    }
  }

  #[must_use]
  pub fn list(&self) -> Option<&[String]> {
    match self {
      Self::Bool(_) | Self::Integer(_) | Self::Text(_) => None,
      Self::List(list) => Some(list),
    }
  }

  #[must_use]
  pub fn text(&self) -> Option<&str> {
    match self {
      Self::Bool(_) | Self::Integer(_) | Self::List(_) => None,
      Self::Text(text) => Some(text),
    }
  }
}

impl Display for SettingValue {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Bool(bool) => write!(f, "{bool}"),
      Self::Integer(integer) => write!(f, "{integer}"),
      Self::List(list) => {
        write!(
          f,
          "{}",
          serde_json::to_string(list).map_err(|_| fmt::Error)?
        )
      }
      Self::Text(text) => write!(f, "{text}"),
    }
  }
}

impl From<&str> for SettingValue {
  fn from(text: &str) -> Self {
    Self::Text(text.into())
  }
}

impl From<Vec<String>> for SettingValue {
  fn from(list: Vec<String>) -> Self {
    Self::List(list)
  }
}

impl From<String> for SettingValue {
  fn from(text: String) -> Self {
    Self::Text(text)
  }
}

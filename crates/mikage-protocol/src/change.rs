use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Change {
  pub key: SettingKey,
  pub scope: Scope,
  pub value: Option<SettingValue>,
}

impl From<Change> for Event {
  fn from(Change { key, scope, value }: Change) -> Self {
    Self::SettingChanged { key, scope, value }
  }
}

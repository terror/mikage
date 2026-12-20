use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Change {
  pub key: SettingKey,
  pub scope: Scope,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub value: Option<SettingValue>,
}

impl From<Change> for Event {
  fn from(Change { key, scope, value }: Change) -> Self {
    Self::SettingChanged { key, scope, value }
  }
}

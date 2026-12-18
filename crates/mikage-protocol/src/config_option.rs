use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ConfigOption {
  pub category: Option<String>,
  pub current: String,
  pub id: String,
  pub name: String,
  pub values: Vec<ConfigValue>,
}

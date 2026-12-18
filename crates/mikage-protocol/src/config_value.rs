use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ConfigValue {
  pub name: String,
  pub value: String,
}

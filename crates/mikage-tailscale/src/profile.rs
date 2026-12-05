use super::*;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Profile {
  #[serde(rename = "ID")]
  pub id: UserId,
}

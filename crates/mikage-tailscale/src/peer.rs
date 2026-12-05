use super::*;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Peer {
  #[serde(default, rename = "Tags")]
  pub tags: Vec<String>,
}

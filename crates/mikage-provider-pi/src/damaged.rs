use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub(crate) enum Damaged {
  Response {
    id: String,
  },
  #[serde(other)]
  Unknown,
}

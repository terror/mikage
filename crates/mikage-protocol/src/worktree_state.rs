use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum WorktreeState {
  Adding,
  Failed { message: String },
  Ready,
}

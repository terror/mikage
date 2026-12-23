use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum CompactionState {
  Completed { reduction: Option<Reduction> },
  Failed { message: Option<String> },
  Running,
  Stopped,
}

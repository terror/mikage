use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum CompactionState {
  Completed { reduction: Option<Reduction> },
  Failed { message: Option<String> },
  Running,
  Stopped,
}

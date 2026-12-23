use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct WorktreeRequest {
  pub base: Option<String>,
  pub checkpoint: Option<String>,
  pub fetch: Option<String>,
}

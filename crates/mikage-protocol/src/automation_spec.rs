use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct AutomationSpec {
  pub config: BTreeMap<String, String>,
  pub destination: Destination,
  pub harness: HarnessName,
  pub project: ProjectId,
  pub prompt: String,
  pub schedule: Schedule,
  pub title: String,
}

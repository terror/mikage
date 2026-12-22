use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Session {
  pub capabilities: Capabilities,
  pub commands: Vec<SlashCommand>,
  pub harness: HarnessName,
  pub jobs: Vec<Job>,
  pub native: Option<String>,
  pub options: Vec<ConfigOption>,
  pub state: SessionState,
  pub thread: ThreadId,
}

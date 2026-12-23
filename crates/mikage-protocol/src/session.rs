use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
  pub capabilities: Capabilities,
  pub commands: Vec<SlashCommand>,
  pub ended: Option<Timestamp>,
  pub harness: HarnessName,
  pub jobs: Vec<Job>,
  pub native: Option<String>,
  pub options: Vec<ConfigOption>,
  pub since: Option<RunId>,
  pub state: SessionState,
  pub thread: ThreadId,
}

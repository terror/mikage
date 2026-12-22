use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Thread {
  pub archived: bool,
  pub base: Option<String>,
  pub branch: Option<String>,
  pub changes: Vec<FileChange>,
  pub commit: Option<CommitState>,
  pub config: BTreeMap<String, String>,
  pub fork: Option<Fork>,
  pub harness: Option<HarnessName>,
  pub parent: Option<ThreadId>,
  pub project: ProjectId,
  pub pull_request: Option<PullRequest>,
  pub remote: Option<String>,
  pub renamed: bool,
  #[serde(flatten)]
  pub state: ThreadState,
  pub title: String,
  pub uncommitted: bool,
  pub viewed: Option<RunId>,
  pub worktree: Utf8PathBuf,
  pub worktree_state: WorktreeState,
}

impl Thread {
  #[must_use]
  pub fn is_open(&self) -> bool {
    self.open().is_some()
  }

  #[must_use]
  pub fn open(&self) -> Option<&Open> {
    match &self.state {
      ThreadState::Closed => None,
      ThreadState::Open(open) => Some(open),
    }
  }

  #[must_use]
  pub fn paused(&self) -> bool {
    self.open().is_some_and(|open| open.paused)
  }

  #[must_use]
  pub fn pinned(&self) -> bool {
    self.open().is_some_and(|open| open.pinned)
  }

  #[must_use]
  pub fn snoozed(&self) -> Option<Timestamp> {
    self.open()?.snoozed
  }
}

use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Thread {
  pub archived: bool,
  pub base: Option<String>,
  pub branch: Option<String>,
  pub changes: Vec<FileChange>,
  pub commit: Option<CommitState>,
  pub config: BTreeMap<String, String>,
  pub fork: Option<Fork>,
  pub harness: Option<HarnessName>,
  pub maker: Option<ThreadId>,
  #[serde(skip)]
  pub named: Option<String>,
  pub parent: Option<ThreadId>,
  pub project: ProjectId,
  pub pull_request: Option<PullRequest>,
  pub remote: Option<String>,
  pub renamed: bool,
  #[serde(skip)]
  pub request: WorktreeRequest,
  pub setup: Setup,
  #[serde(flatten)]
  pub state: ThreadState,
  pub title: String,
  pub uncommitted: bool,
  pub upstream: Option<Upstream>,
  pub viewed: Option<RunId>,
  pub worktree: Utf8PathBuf,
  pub worktree_state: WorktreeState,
}

impl Thread {
  pub const SIDE_CHAT: &str = "Side chat";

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
    self.queue() != QueueState::Flowing
  }

  #[must_use]
  pub fn pinned(&self) -> bool {
    self.open().is_some_and(|open| open.pinned)
  }

  #[must_use]
  pub fn queue(&self) -> QueueState {
    self.open().map_or_default(|open| open.queue)
  }

  #[must_use]
  pub fn resuming(&self) -> Option<Timestamp> {
    match self.queue() {
      QueueState::Flowing | QueueState::Paused => None,
      QueueState::Resuming { at } => Some(at),
    }
  }

  #[must_use]
  pub fn side_chat(&self) -> bool {
    self.fork.as_ref().is_some_and(|fork| fork.side)
  }

  #[must_use]
  pub fn snoozed(&self) -> Option<Timestamp> {
    self.open()?.snoozed
  }
}

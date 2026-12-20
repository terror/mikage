use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[expect(clippy::struct_excessive_bools)]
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
  pub paused: bool,
  pub pinned: bool,
  pub project: ProjectId,
  pub pull_request: Option<PullRequest>,
  pub remote: Option<String>,
  pub renamed: bool,
  pub snoozed: Option<Timestamp>,
  pub state: ThreadState,
  pub title: String,
  pub uncommitted: bool,
  pub viewed: Option<RunId>,
  pub worktree: Utf8PathBuf,
  pub worktree_state: WorktreeState,
}

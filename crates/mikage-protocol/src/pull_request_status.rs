use super::*;

#[skip_serializing_none]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PullRequestStatus {
  pub checks: Checks,
  pub review: Option<ReviewDecision>,
  pub state: PullRequestState,
}

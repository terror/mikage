use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PullRequest {
  pub number: u64,
  pub status: Option<PullRequestStatus>,
  pub title: String,
  pub url: String,
}

impl PullRequest {
  #[must_use]
  pub fn watched(&self) -> bool {
    self.status.is_none_or(|status| status.state.open())
  }
}

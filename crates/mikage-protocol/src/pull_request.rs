use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PullRequest {
  pub number: u64,
  pub title: String,
  pub url: String,
}

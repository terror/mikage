use super::*;

#[derive(Deserialize)]
pub(crate) struct View {
  number: u64,
  state: ViewState,
  title: String,
  pub(crate) url: String,
}

impl View {
  pub(crate) const FIELDS: &str = "number,state,title,url";

  pub(crate) fn open(&self) -> bool {
    self.state == ViewState::Open
  }

  pub(crate) fn parse(output: &str) -> Result<Self> {
    serde_json::from_str(output).context(error::GitHubJson { output })
  }

  pub(crate) fn pull_request(
    self,
    status: Option<PullRequestStatus>,
  ) -> PullRequest {
    PullRequest {
      number: self.number,
      status,
      title: self.title,
      url: self.url,
    }
  }
}

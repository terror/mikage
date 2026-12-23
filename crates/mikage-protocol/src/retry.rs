use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Retry {
  pub attempt: u32,
  pub limit: Option<u32>,
  pub reason: String,
  pub state: RetryState,
}

impl Retry {
  #[must_use]
  pub fn retrying(&self) -> bool {
    matches!(self.state, RetryState::Retrying { .. })
  }
}

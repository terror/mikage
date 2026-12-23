use super::*;

#[derive(Deserialize)]
pub(crate) struct Check {
  conclusion: Option<String>,
  state: Option<String>,
  status: Option<String>,
}

impl Check {
  pub(crate) fn state(&self) -> Option<CheckState> {
    if self
      .status
      .as_deref()
      .is_some_and(|status| !status.is_empty() && status != "COMPLETED")
    {
      return Some(CheckState::Pending);
    }

    let outcome = self
      .conclusion
      .as_deref()
      .filter(|conclusion| !conclusion.is_empty())
      .or(self.state.as_deref())?;

    match outcome {
      "ACTION_REQUIRED" | "EXPECTED" | "PENDING" => Some(CheckState::Pending),
      "CANCELLED" | "ERROR" | "FAILURE" | "STARTUP_FAILURE" | "TIMED_OUT" => {
        Some(CheckState::Failing)
      }
      "SUCCESS" => Some(CheckState::Passing),
      _ => None,
    }
  }
}

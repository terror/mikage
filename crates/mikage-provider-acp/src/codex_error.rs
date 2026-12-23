use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CodexError {
  additional_details: Option<String>,
  message: String,
  will_retry: bool,
}

impl CodexError {
  pub(crate) fn parse(meta: Option<&v1::Meta>) -> Option<Self> {
    Self::deserialize(meta?.get("codex")?.get("error")?).ok()
  }

  pub(crate) fn retry(self, previous: Option<&Retry>) -> Option<Retry> {
    if !self.will_retry {
      return None;
    }

    let progress = self.message.split_whitespace().find_map(|word| {
      let (attempt, limit) = word.split_once('/')?;

      Some((attempt.parse::<u32>().ok()?, limit.parse::<u32>().ok()?))
    });

    let (attempt, limit) = match progress {
      Some((attempt, limit)) => (attempt, Some(limit)),
      None => (previous.map_or(0, |retry| retry.attempt) + 1, None),
    };

    let reason = self
      .additional_details
      .map(|details| details.trim().to_owned())
      .filter(|details| !details.is_empty())
      .unwrap_or(self.message);

    Some(Retry {
      attempt,
      limit,
      reason,
      state: RetryState::Retrying { wait: None },
    })
  }
}

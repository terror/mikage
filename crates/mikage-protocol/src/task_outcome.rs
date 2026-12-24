use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum TaskOutcome {
  Cancelled,
  Completed { result: String },
  Failed { message: String },
}

impl TaskOutcome {
  #[must_use]
  pub fn name(&self) -> &'static str {
    match self {
      Self::Cancelled => "cancelled",
      Self::Completed { .. } => "completed",
      Self::Failed { .. } => "failed",
    }
  }

  #[must_use]
  pub fn text(&self) -> Option<&str> {
    match self {
      Self::Cancelled => None,
      Self::Completed { result } => Some(result),
      Self::Failed { message } => Some(message),
    }
  }
}

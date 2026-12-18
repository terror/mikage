use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum TaskState {
  Cancelled,
  Completed { result: String },
  Failed { message: String },
  Running,
}

impl TaskState {
  pub fn name(&self) -> &'static str {
    match self {
      Self::Cancelled => "cancelled",
      Self::Completed { .. } => "completed",
      Self::Failed { .. } => "failed",
      Self::Running => "running",
    }
  }
}

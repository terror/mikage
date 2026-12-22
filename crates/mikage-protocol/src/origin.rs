use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Origin {
  Agent {
    thread: ThreadId,
  },
  Automation {
    automation: AutomationId,
  },
  Harness,
  Task {
    task: TaskId,
  },
  #[default]
  User,
}

impl Origin {
  pub fn is_user(&self) -> bool {
    *self == Self::User
  }
}

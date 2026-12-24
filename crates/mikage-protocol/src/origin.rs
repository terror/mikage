use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize, VariantNames,
)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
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

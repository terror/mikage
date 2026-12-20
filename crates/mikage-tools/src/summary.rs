use super::*;

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Summary {
  automation_id: String,
  harness: String,
  next_run: Option<String>,
  options: BTreeMap<String, String>,
  paused: bool,
  prompt: String,
  schedule: String,
  thread_id: Option<String>,
  title: String,
}

impl Summary {
  pub(crate) fn new(id: AutomationId, automation: &Automation) -> Self {
    let spec = &automation.spec;

    Self {
      automation_id: id.to_string(),
      harness: spec.harness.to_string(),
      next_run: automation.next.map(|next| next.to_string()),
      options: spec.config.clone(),
      paused: automation.paused,
      prompt: spec.prompt.clone(),
      schedule: spec.schedule.to_string(),
      thread_id: match spec.destination {
        Destination::NewThread => None,
        Destination::Thread { thread } => Some(thread.to_string()),
      },
      title: spec.title.clone(),
    }
  }
}

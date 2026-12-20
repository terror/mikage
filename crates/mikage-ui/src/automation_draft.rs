use super::*;

const SETUP: &str = "Set this up as an automation with your \
  create_automation tool: pick the schedule (cron in the server's local time, \
  an interval or once), a short title, and a prompt that does the work on its \
  own each run. Runs post in this thread unless each one should start fresh \
  in its own worktree (this_thread: false). Then confirm the title and \
  schedule back to me in a sentence or two. Don't do the work now unless I \
  ask for a dry run.";

#[derive(Debug, Default)]
pub(crate) struct AutomationDraft {
  pub(crate) project: Option<ProjectId>,
  pub(crate) prompt: TextEdit,
}

impl AutomationDraft {
  pub(crate) fn change(
    id: AutomationId,
    automation: &Automation,
    now: i64,
  ) -> String {
    let spec = &automation.spec;

    format!(
      "Change the automation “{}”\n\n\
       Use your update_automation tool on automation {id}. Its schedule is {} \
       ({}), its harness {}, and its prompt:\n\n\
       {}\n\n\
       Ask me what to change, then confirm the new schedule back to me.",
      spec.title,
      automations::words(&spec.schedule, now),
      spec.schedule,
      spec.harness,
      spec.prompt,
    )
  }

  pub(crate) fn request(text: &str) -> Option<&str> {
    text.strip_suffix(SETUP)?.strip_suffix("\n\n")
  }

  pub(crate) fn setup(request: &str) -> String {
    format!("{}\n\n{SETUP}", request.trim())
  }
}

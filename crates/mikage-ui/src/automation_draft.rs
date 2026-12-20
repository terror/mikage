use super::*;

const SETUP: &str = "Set this up as an automation with your \
  create_automation tool: pick the schedule (cron in the server's local time, \
  an interval or once), a short title, and a prompt that does the work on its \
  own each run. Runs post in this thread unless each one should start fresh \
  in its own worktree (this_thread: false).";

#[derive(Debug, Default)]
pub(crate) struct AutomationDraft {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) config: BTreeMap<String, String>,
  pub(crate) harness: Option<HarnessName>,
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
    text
      .split_once(SETUP)
      .and_then(|(request, _)| request.strip_suffix("\n\n"))
  }

  pub(crate) fn setup(
    request: &str,
    harness: &HarnessName,
    options: &BTreeMap<String, String>,
  ) -> String {
    let options = if options.is_empty() {
      String::new()
    } else {
      format!(" and options: {}", json!(options))
    };

    format!(
      "{}\n\n{SETUP} Pass harness: \"{harness}\"{options} so each run uses \
       the harness, model and permissions I picked. Then confirm the title and \
       schedule back to me in a sentence or two. Don't do the work now unless \
       I ask for a dry run.",
      request.trim(),
    )
  }
}

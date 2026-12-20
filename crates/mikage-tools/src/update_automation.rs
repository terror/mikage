use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
  #[schemars(
    description = "An automation id returned by create_automation or \
                   list_automations.",
    with = "String"
  )]
  automation_id: AutomationId,
  #[schemars(
    description = "Harness for the runs, such as claude-code, codex \
                            or pi.",
    with = "Option<String>"
  )]
  harness: Option<HarnessName>,
  #[schemars(
    description = "Harness options for the threads a new-thread automation \
                   starts, such as {\"effort\": \"high\"}. Replaces the current \
                   options."
  )]
  options: Option<BTreeMap<String, String>>,
  #[schemars(description = "True pauses the automation, false resumes it.")]
  paused: Option<bool>,
  #[schemars(description = "The prompt each run sends.")]
  prompt: Option<String>,
  schedule: Option<ScheduleArgument>,
  #[schemars(
    description = "True posts each run in this thread, false starts a new \
                   thread per run."
  )]
  this_thread: Option<bool>,
  #[schemars(description = "Short title.")]
  title: Option<String>,
}

pub struct UpdateAutomation(pub Orchestrator);

impl TypedTool for UpdateAutomation {
  const DESCRIPTION: &'static str = "Change an automation in this project: its \
    title, prompt, schedule, harness, options or destination, or pause and \
    resume it. Only the fields you pass change.";

  const NAME: &'static str = "update_automation";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Summary;

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Summary, ToolError> {
    let id = arguments.automation_id;

    let automation = self
      .0
      .state()
      .borrow()
      .automations()
      .get(&id)
      .filter(|automation| automation.spec.project == caller.project)
      .cloned()
      .context(tool_error::AutomationNotFound { id })?;

    let current = automation.spec;

    let spec = AutomationSpec {
      config: arguments.options.unwrap_or(current.config),
      destination: arguments
        .this_thread
        .map_or(current.destination, |this_thread| {
          destination(&caller, this_thread)
        }),
      harness: arguments.harness.unwrap_or(current.harness),
      project: current.project,
      prompt: arguments.prompt.unwrap_or(current.prompt),
      schedule: match arguments.schedule {
        Some(schedule) => schedule.schedule()?,
        None => current.schedule,
      },
      title: arguments.title.unwrap_or(current.title),
    };

    self
      .0
      .execute(
        None,
        Command::UpdateAutomation {
          automation: id,
          spec,
        },
      )
      .await?;

    let toggle = match arguments.paused {
      Some(true) if !automation.paused => {
        Some(Command::PauseAutomation { automation: id })
      }
      Some(false) if automation.paused => {
        Some(Command::ResumeAutomation { automation: id })
      }
      _ => None,
    };

    if let Some(command) = toggle {
      self.0.execute(None, command).await?;
    }

    let state = self.0.state().borrow().clone();

    let updated = state
      .automations()
      .get(&id)
      .context(tool_error::AutomationNotFound { id })?;

    Ok(Summary::new(id, updated))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture, mikage_protocol::ProjectId};

  #[tokio::test]
  async fn update() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let caller = parent(&fixture).await;

    let created = call(
      &CreateAutomation(orchestrator.clone()),
      caller.clone(),
      serde_json::json!({
        "prompt": "bar",
        "schedule": {"type": "interval", "minutes": 5},
        "this_thread": false,
      }),
    )
    .await
    .unwrap();

    let id = created["automation_id"].as_str().unwrap().to_owned();

    let tool = UpdateAutomation(orchestrator.clone());

    let update = |caller: Caller, arguments: serde_json::Value| {
      call(&tool, caller, arguments)
    };

    assert_eq!(
      update(
        caller.clone(),
        serde_json::json!({
          "automation_id": id,
          "options": {"effort": "high"},
          "paused": true,
          "schedule": {"type": "cron", "expression": "0 9 * * 1-5"},
          "this_thread": true,
          "title": "baz",
        }),
      )
      .await
      .unwrap(),
      serde_json::json!({
        "automation_id": id,
        "harness": "foo",
        "next_run": null,
        "options": {"effort": "high"},
        "paused": true,
        "prompt": "bar",
        "schedule": "cron 0 9 * * 1-5",
        "thread_id": caller.thread.to_string(),
        "title": "baz",
      }),
    );

    assert_eq!(
      update(
        caller.clone(),
        serde_json::json!({"automation_id": id, "paused": false}),
      )
      .await
      .unwrap()["paused"],
      false,
    );

    let elsewhere = Caller {
      project: ProjectId::generate(),
      ..caller.clone()
    };

    for (caller, arguments, expected) in [
      (
        elsewhere,
        serde_json::json!({"automation_id": id, "title": "qux"}),
        format!("automation `{id}` not found"),
      ),
      (
        caller.clone(),
        serde_json::json!({
          "automation_id": id,
          "schedule": {"type": "interval", "minutes": 0},
        }),
        "minutes must be at least 1".into(),
      ),
    ] {
      assert_eq!(update(caller, arguments).await.unwrap_err(), expected);
    }
  }
}

use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Arguments {
  #[schemars(
    description = "An automation id returned by create_automation or \
                   list_automations."
  )]
  automation_id: String,
  #[schemars(
    description = "Harness for the runs, such as claude-code, codex \
                            or pi."
  )]
  harness: Option<String>,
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

impl UpdateAutomation {
  async fn update(
    &self,
    caller: &Caller,
    arguments: Arguments,
  ) -> Result<Summary, String> {
    let id = arguments
      .automation_id
      .parse::<AutomationId>()
      .map_err(|error| error.to_string())?;

    let automation = self
      .0
      .state()
      .borrow()
      .automations()
      .get(&id)
      .filter(|automation| automation.spec.project == caller.project)
      .cloned()
      .ok_or_else(|| format!("automation `{id}` not found"))?;

    let current = automation.spec;

    let spec = AutomationSpec {
      config: arguments.options.unwrap_or(current.config),
      destination: match arguments.this_thread {
        Some(true) => Destination::Thread {
          thread: caller.thread,
        },
        Some(false) => Destination::NewThread,
        None => current.destination,
      },
      harness: match arguments.harness {
        Some(harness) => harness
          .parse::<HarnessName>()
          .map_err(|error| error.to_string())?,
        None => current.harness,
      },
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
      .await
      .map_err(|error| error.to_string())?;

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
      self
        .0
        .execute(None, command)
        .await
        .map_err(|error| error.to_string())?;
    }

    let state = self.0.state().borrow().clone();

    let updated = state
      .automations()
      .get(&id)
      .ok_or_else(|| format!("automation `{id}` not found"))?;

    Ok(Summary::new(id, updated))
  }
}

impl Tool for UpdateAutomation {
  fn call(
    &self,
    caller: Caller,
    arguments: JsonObject,
  ) -> BoxFuture<'_, CallToolResult> {
    Box::pin(async move {
      let arguments = match super::arguments::<Arguments>(arguments) {
        Ok(arguments) => arguments,
        Err(error) => return error,
      };

      match self.update(&caller, arguments).await {
        Ok(output) => success(output),
        Err(error) => failure(error),
      }
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    rmcp::model::Tool::new(
      "update_automation",
      "Change an automation in this project: its title, prompt, schedule, \
       harness, options or destination, or pause and resume it. Only the \
       fields you pass change.",
      Arc::new(JsonObject::new()),
    )
    .with_input_schema::<Arguments>()
    .with_output_schema::<Summary>()
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{Exposure, ProjectId, SessionId},
  };

  fn object(value: serde_json::Value) -> JsonObject {
    serde_json::from_value(value).unwrap()
  }

  #[tokio::test]
  async fn update() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let caller = Caller {
      exposure: Exposure::Direct,
      harness: "foo".parse().unwrap(),
      project,
      session: SessionId::generate(),
      thread,
    };

    let created = CreateAutomation(orchestrator.clone())
      .call(
        caller.clone(),
        object(serde_json::json!({
          "prompt": "bar",
          "schedule": {"type": "interval", "minutes": 5},
          "this_thread": false,
        })),
      )
      .await
      .structured_content
      .unwrap();

    let id = created["automation_id"].as_str().unwrap().to_owned();

    let tool = UpdateAutomation(orchestrator.clone());

    let call = |caller: Caller, arguments: serde_json::Value| {
      tool.call(caller, object(arguments))
    };

    assert_eq!(
      call(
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
      .structured_content
      .unwrap(),
      serde_json::json!({
        "automation_id": id,
        "harness": "foo",
        "next_run": null,
        "options": {"effort": "high"},
        "paused": true,
        "prompt": "bar",
        "schedule": "cron 0 9 * * 1-5",
        "thread_id": thread.to_string(),
        "title": "baz",
      }),
    );

    assert_eq!(
      call(
        caller.clone(),
        serde_json::json!({"automation_id": id, "paused": false}),
      )
      .await
      .structured_content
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
      assert_eq!(
        call(caller, arguments).await.content[0]
          .as_text()
          .unwrap()
          .text,
        expected,
      );
    }
  }
}

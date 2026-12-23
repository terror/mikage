use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {
  #[schemars(
    description = "Harness options for the thread the automation starts when \
                   this one is closed, such as {\"effort\": \"high\"}. \
                   Defaults to the settings."
  )]
  #[serde(default)]
  options: BTreeMap<String, String>,
  #[schemars(description = "The prompt each run sends.")]
  prompt: String,
  #[schemars(
    description = "Optional key that makes retries safe: a second call with \
                   the same request_id returns the first automation."
  )]
  request_id: Option<String>,
  schedule: ScheduleArgument,
  #[schemars(
    description = "Short title. Defaults to the prompt's first line."
  )]
  title: Option<String>,
}

pub(crate) struct CreateAutomation(pub(crate) Gate);

impl TypedTool for CreateAutomation {
  const DESCRIPTION: &'static str = "Schedule a prompt in this project: on a \
    cron expression, every N minutes, or once at a time. Each run posts in \
    this thread, where the user changes it by talking to you. The user can \
    see, pause and delete it in mikage.";

  const NAME: &'static str = "create_automation";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Summary;

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Summary, ToolError> {
    let title = arguments
      .title
      .unwrap_or_else(|| PromptText::title(&arguments.prompt, &[]));

    let ceiling = Ceiling::of(&self.0.state().borrow(), caller.session);

    let config = match ceiling {
      Some(ceiling) => ceiling.fill(arguments.options),
      None => arguments.options,
    };

    let response = self
      .0
      .execute(
        &caller,
        command::<Self>(&caller, arguments.request_id),
        Command::CreateAutomation {
          spec: AutomationSpec {
            config,
            harness: caller.harness.clone(),
            project: caller.project,
            prompt: arguments.prompt,
            schedule: arguments.schedule.schedule()?,
            title,
          },
          thread: Some(caller.thread),
        },
      )
      .await?;

    let Response::AutomationCreated { automation } = response else {
      return tool_error::UnexpectedResponse { response }.fail();
    };

    let state = self.0.state().borrow().clone();

    let created = state
      .automations()
      .get(&automation)
      .context(tool_error::AutomationNotFound { id: automation })?;

    Ok(Summary::new(automation, created))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture};

  #[tokio::test]
  async fn ceiling() {
    let fixture = Fixture::with_harnesses(vec![Fixture::harness(
      "foo",
      &[(
        "FAKE_AGENT_MODES",
        r#"{"currentModeId":"default","availableModes":[{"id":"default","name":"Default"},{"id":"plan","name":"Plan"},{"id":"bypassPermissions","name":"Bypass"}]}"#,
      )],
    )]);

    let orchestrator = &fixture.orchestrator;

    let caller = parent(&fixture).await;

    orchestrator
      .configure(caller.thread, "mode".into(), "plan".into())
      .await
      .unwrap();

    let caller = Caller {
      session: orchestrator
        .start_session(caller.thread, &caller.harness)
        .await
        .unwrap(),
      ..caller
    };

    let bypass = "mode `bypassPermissions` is above this session's mode `plan`";

    assert_eq!(
      call(
        &CreateAutomation(Gate::new(orchestrator)),
        caller.clone(),
        serde_json::json!({
          "options": {"mode": "bypassPermissions"},
          "prompt": "bar",
          "schedule": {"type": "interval", "minutes": 5},
        }),
      )
      .await
      .unwrap_err(),
      bypass,
    );

    let created = call(
      &CreateAutomation(Gate::new(orchestrator)),
      caller.clone(),
      serde_json::json!({
        "prompt": "bar",
        "schedule": {"type": "interval", "minutes": 5},
      }),
    )
    .await
    .unwrap();

    assert_eq!(created["options"], serde_json::json!({"mode": "plan"}));

    let tool = UpdateAutomation(Gate::new(orchestrator));

    let update =
      |arguments: serde_json::Value| call(&tool, caller.clone(), arguments);

    assert_eq!(
      update(serde_json::json!({"options": {"mode": "bypassPermissions"}}))
        .await
        .unwrap_err(),
      bypass,
    );

    assert_eq!(
      update(serde_json::json!({"options": {}})).await.unwrap()["options"],
      serde_json::json!({"mode": "plan"}),
    );

    let thread = orchestrator
      .create_thread(CommandId::generate(), caller.project, "baz", None)
      .await
      .unwrap();

    orchestrator
      .configure(thread, "mode".into(), "bypassPermissions".into())
      .await
      .unwrap();

    orchestrator
      .start_session(thread, &caller.harness)
      .await
      .unwrap();

    let spec = orchestrator
      .state()
      .borrow()
      .automations()
      .values()
      .next()
      .unwrap()
      .spec
      .clone();

    let Response::AutomationCreated { automation } = orchestrator
      .execute(
        None,
        Command::CreateAutomation {
          spec,
          thread: Some(thread),
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    assert_eq!(
      update(serde_json::json!({
        "automation_id": automation,
        "paused": true,
      }))
      .await
      .unwrap()["paused"],
      true,
    );

    for (key, value) in [("prompt", "qux".into()), ("paused", false.into())] {
      assert_eq!(
        update(serde_json::Value::Object(
          [
            ("automation_id".into(), automation.to_string().into()),
            (key.into(), value),
          ]
          .into_iter()
          .collect(),
        ))
        .await
        .unwrap_err(),
        format!(
          "automation `{automation}` runs in a thread with mode \
           `bypassPermissions`, above this session's mode `plan`"
        ),
      );
    }
  }

  #[tokio::test]
  async fn create() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let caller = parent(&fixture).await;

    let tool = CreateAutomation(Gate::new(orchestrator));

    let create =
      |arguments: serde_json::Value| call(&tool, caller.clone(), arguments);

    let arguments = serde_json::json!({
      "prompt": "bar\nbaz",
      "request_id": "qux",
      "schedule": {"type": "once", "at": "2999-01-01T00:00:00Z"},
    });

    let first = create(arguments.clone()).await.unwrap();

    assert_eq!(create(arguments).await.unwrap(), first);

    assert_eq!(
      first,
      serde_json::json!({
        "automation_id": first["automation_id"],
        "harness": "foo",
        "next_run": "2999-01-01T00:00:00Z",
        "options": {},
        "paused": false,
        "prompt": "bar\nbaz",
        "schedule": "once at 2999-01-01T00:00:00Z",
        "thread_id": caller.thread.to_string(),
        "title": "bar",
      }),
    );

    let created = create(serde_json::json!({
      "prompt": "bar",
      "options": {"effort": "high"},
      "schedule": {"type": "interval", "minutes": 5},
      "title": "baz",
    }))
    .await
    .unwrap();

    assert_eq!(created["options"], serde_json::json!({"effort": "high"}));

    assert_eq!(orchestrator.state().borrow().automations().len(), 2);

    for (schedule, expected) in [
      (
        serde_json::json!({"type": "cron", "expression": "* * *"}),
        "cron expression `* * *` must have 5 fields",
      ),
      (
        serde_json::json!({"type": "interval", "minutes": 0}),
        "minutes must be at least 1",
      ),
      (
        serde_json::json!({"type": "once", "at": "2000-01-01T00:00:00Z"}),
        "schedule has no run in the future",
      ),
    ] {
      assert_eq!(
        create(serde_json::json!({"prompt": "bar", "schedule": schedule}))
          .await
          .unwrap_err(),
        expected,
      );
    }
  }
}

use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
  #[schemars(
    description = "Harness for the runs, such as claude-code, codex or pi. \
                   Defaults to this thread's harness.",
    with = "Option<String>"
  )]
  harness: Option<HarnessName>,
  #[schemars(
    description = "Harness options for the threads a new-thread automation \
                   starts, such as {\"effort\": \"high\"}. Defaults to the \
                   settings."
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
  #[serde(default = "Arguments::this_thread")]
  #[schemars(
    description = "Post each run in this thread. False starts a new thread \
                   per run. Defaults to true."
  )]
  this_thread: bool,
  #[schemars(
    description = "Short title. Defaults to the prompt's first line."
  )]
  title: Option<String>,
}

impl Arguments {
  fn this_thread() -> bool {
    true
  }
}

pub struct CreateAutomation(pub Orchestrator);

impl TypedTool for CreateAutomation {
  const DESCRIPTION: &'static str = "Schedule a prompt in this project: on a \
    cron expression, every N minutes, or once at a time. Each run posts in \
    this thread, or in a new thread per run. The user can see, pause and \
    delete it in mikage.";

  const NAME: &'static str = "create_automation";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Summary;

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Summary, ToolError> {
    let title = arguments.title.unwrap_or_else(|| title(&arguments.prompt));

    let response = self
      .0
      .execute(
        command::<Self>(&caller, arguments.request_id),
        Command::CreateAutomation {
          spec: AutomationSpec {
            config: arguments.options,
            destination: destination(&caller, arguments.this_thread),
            harness: arguments.harness.unwrap_or(caller.harness),
            project: caller.project,
            prompt: arguments.prompt,
            schedule: arguments.schedule.schedule()?,
            title,
          },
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
  async fn create() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let caller = parent(&fixture).await;

    let tool = CreateAutomation(orchestrator.clone());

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
      "this_thread": false,
      "title": "baz",
    }))
    .await
    .unwrap();

    assert_eq!(created["thread_id"], serde_json::Value::Null);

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

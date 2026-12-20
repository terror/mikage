use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Arguments {
  #[schemars(
    description = "Harness for the runs, such as claude-code, codex or pi. \
                   Defaults to this thread's harness."
  )]
  harness: Option<String>,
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

impl CreateAutomation {
  const TITLE: usize = 60;

  async fn create(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Summary, String> {
    let harness = match arguments.harness {
      Some(harness) => harness
        .parse::<HarnessName>()
        .map_err(|error| error.to_string())?,
      None => caller.harness,
    };

    let title = arguments.title.unwrap_or_else(|| {
      arguments
        .prompt
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(Self::TITLE)
        .collect()
    });

    let command = arguments.request_id.map(|request| {
      CommandId::derive(&[
        &caller.session.to_string(),
        "create_automation",
        &request,
      ])
    });

    let response = self
      .0
      .execute(
        command,
        Command::CreateAutomation {
          spec: AutomationSpec {
            config: arguments.options,
            destination: if arguments.this_thread {
              Destination::Thread {
                thread: caller.thread,
              }
            } else {
              Destination::NewThread
            },
            harness,
            project: caller.project,
            prompt: arguments.prompt,
            schedule: arguments.schedule.schedule()?,
            title,
          },
        },
      )
      .await
      .map_err(|error| error.to_string())?;

    let Response::AutomationCreated { automation } = response else {
      return Err(format!("unexpected response: {response:?}"));
    };

    let state = self.0.state().borrow().clone();

    let created = state
      .automations()
      .get(&automation)
      .ok_or_else(|| format!("automation `{automation}` not found"))?;

    Ok(Summary::new(automation, created))
  }
}

impl Tool for CreateAutomation {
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

      match self.create(caller, arguments).await {
        Ok(output) => success(output),
        Err(error) => failure(error),
      }
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    rmcp::model::Tool::new(
      "create_automation",
      "Schedule a prompt in this project: on a cron expression, every N \
       minutes, or once at a time. Each run posts in this thread, or in a new \
       thread per run. The user can see, pause and delete it in mikage.",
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
    mikage_protocol::{Exposure, SessionId},
  };

  fn object(value: serde_json::Value) -> JsonObject {
    serde_json::from_value(value).unwrap()
  }

  #[tokio::test]
  async fn create() {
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

    let tool = CreateAutomation(orchestrator.clone());

    let call = |arguments: serde_json::Value| {
      tool.call(caller.clone(), object(arguments))
    };

    let arguments = serde_json::json!({
      "prompt": "bar\nbaz",
      "request_id": "qux",
      "schedule": {"type": "once", "at": "2999-01-01T00:00:00Z"},
    });

    let first = call(arguments.clone()).await.structured_content.unwrap();

    assert_eq!(call(arguments).await.structured_content.unwrap(), first);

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
        "thread_id": thread.to_string(),
        "title": "bar",
      }),
    );

    let created = call(serde_json::json!({
      "prompt": "bar",
      "options": {"effort": "high"},
      "schedule": {"type": "interval", "minutes": 5},
      "this_thread": false,
      "title": "baz",
    }))
    .await
    .structured_content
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
        call(serde_json::json!({"prompt": "bar", "schedule": schedule}))
          .await
          .content[0]
          .as_text()
          .unwrap()
          .text,
        expected,
      );
    }
  }
}

use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Arguments {
  #[schemars(
    description = "Harness for the child thread, such as claude-code, codex \
                   or pi. Defaults to this thread's harness."
  )]
  harness: Option<String>,
  #[schemars(
    description = "Optional key that makes retries safe: a second call with \
                   the same request_id returns the first task."
  )]
  request_id: Option<String>,
  #[schemars(
    description = "Complete instructions for the child agent. It sees \
                   nothing else from this conversation."
  )]
  task: String,
  #[serde(default = "Arguments::timeout")]
  #[schemars(range(min = 1000, max = 45000))]
  timeout_ms: u64,
  #[schemars(description = "Short title for the child thread.")]
  title: Option<String>,
  #[serde(default)]
  #[schemars(
    description = "Block until the task finishes or timeout_ms passes."
  )]
  wait: bool,
  #[serde(default)]
  #[schemars(
    description = "shared: work in this thread's directory. worktree: a new \
                   git worktree branched from this thread's HEAD."
  )]
  workspace: Workspace,
}

impl Arguments {
  fn timeout() -> u64 {
    30_000
  }
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Output {
  #[serde(skip_serializing_if = "Option::is_none")]
  next: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  result: Option<String>,
  run_id: String,
  status: String,
  task_id: String,
  thread_id: String,
  timed_out: bool,
}

pub struct DelegateTask(pub Orchestrator);

impl DelegateTask {
  const NEXT: &str = "The result arrives in this thread as a new message \
                      when the task finishes. Keep working or end your turn; \
                      don't poll.";

  async fn delegate(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Output, String> {
    let harness = match arguments.harness {
      Some(harness) => harness
        .parse::<HarnessName>()
        .map_err(|error| error.to_string())?,
      None => caller.harness,
    };

    let title = arguments.title.unwrap_or_else(|| {
      arguments
        .task
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(60)
        .collect()
    });

    let command = arguments.request_id.map(|request| {
      CommandId::derive(&[
        &caller.session.to_string(),
        "delegate_task",
        &request,
      ])
    });

    let response = self
      .0
      .execute(
        command,
        Command::Delegate {
          harness,
          parent: caller.thread,
          prompt: arguments.task,
          title,
          workspace: arguments.workspace.into(),
        },
      )
      .await
      .map_err(|error| error.to_string())?;

    let Response::Delegated { run, task, thread } = response else {
      return Err(format!("unexpected response: {response:?}"));
    };

    let finished = arguments.wait
      && self
        .0
        .wait_task(
          task,
          Duration::from_millis(arguments.timeout_ms.clamp(1000, 45_000)),
        )
        .await
        .map_err(|error| error.to_string())?;

    let state = self.0.state().borrow().tasks()[&task].state.clone();

    let result = match &state {
      TaskState::Completed { result } => Some(result.clone()),
      TaskState::Failed { message } => Some(message.clone()),
      TaskState::Cancelled | TaskState::Running => None,
    };

    Ok(Output {
      next: (!finished).then(|| Self::NEXT.into()),
      result: finished.then_some(result).flatten(),
      run_id: run.to_string(),
      status: state.name().into(),
      task_id: task.to_string(),
      thread_id: thread.to_string(),
      timed_out: arguments.wait && !finished,
    })
  }
}

impl Tool for DelegateTask {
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

      match self.delegate(caller, arguments).await {
        Ok(output) => success(output),
        Err(error) => failure(error),
      }
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    rmcp::model::Tool::new(
      "delegate_task",
      "Start a child agent in a new mikage thread to work on a task. By \
       default the call returns at once and the child's final answer arrives \
       later in this thread as a <task_result> message. Use wait to block for \
       a short task.",
      Arc::new(JsonObject::new()),
    )
    .with_input_schema::<Arguments>()
    .with_output_schema::<Output>()
  }

  fn direct(&self) -> bool {
    true
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{Exposure, SessionId},
  };

  async fn parent(fixture: &Fixture) -> Caller {
    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    Caller {
      exposure: Exposure::Direct,
      harness: "echo".parse().unwrap(),
      project,
      session: SessionId::generate(),
      thread: orchestrator
        .create_thread(CommandId::generate(), project, "foo", None)
        .await
        .unwrap(),
    }
  }

  fn object(value: serde_json::Value) -> JsonObject {
    serde_json::from_value(value).unwrap()
  }

  #[tokio::test]
  async fn delegate() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let tool = DelegateTask(fixture.orchestrator.clone());

    let call = || {
      tool.call(
        caller.clone(),
        object(serde_json::json!({
          "request_id": "baz",
          "task": "bar",
          "wait": true,
          "workspace": "shared",
        })),
      )
    };

    let first = call().await.structured_content.unwrap();

    assert_eq!(call().await.structured_content.unwrap(), first);

    let state = fixture.orchestrator.state().borrow().clone();

    assert_eq!(state.tasks().len(), 1);

    assert_eq!(state.tasks().values().next().unwrap().wake, None);

    assert_eq!(
      first,
      serde_json::json!({
        "result": "bar",
        "run_id": first["run_id"],
        "status": "completed",
        "task_id": first["task_id"],
        "thread_id": first["thread_id"],
        "timed_out": false,
      }),
    );

    assert_eq!(
      tool
        .call(
          caller,
          object(serde_json::json!({"task": "bar", "harness": "BAD"}))
        )
        .await
        .content[0]
        .as_text()
        .unwrap()
        .text,
      "invalid harness name `BAD`",
    );
  }
}

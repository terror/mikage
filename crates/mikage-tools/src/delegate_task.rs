use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
  #[schemars(
    description = "Harness for the child thread, such as claude-code, codex \
                   or pi. Defaults to this thread's harness.",
    with = "Option<String>"
  )]
  harness: Option<HarnessName>,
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
pub struct Output {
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
}

impl TypedTool for DelegateTask {
  const DESCRIPTION: &'static str = "Start a child agent in a new mikage \
    thread to work on a task. By default the call returns at once and the \
    child's final answer arrives later in this thread as a <task_result> \
    message. Use wait to block for a short task.";

  const DIRECT: bool = true;

  const NAME: &'static str = "delegate_task";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Output, ToolError> {
    let title = arguments
      .title
      .unwrap_or_else(|| PromptText::title(&arguments.task));

    let response = self
      .0
      .execute(
        command::<Self>(&caller, arguments.request_id),
        Command::Delegate {
          harness: arguments.harness.unwrap_or(caller.harness),
          parent: caller.thread,
          prompt: arguments.task,
          title,
          workspace: arguments.workspace.into(),
        },
      )
      .await?;

    let Response::Delegated { run, task, thread } = response else {
      return tool_error::UnexpectedResponse { response }.fail();
    };

    let finished = arguments.wait
      && self
        .0
        .wait_task(
          task,
          Duration::from_millis(arguments.timeout_ms.clamp(1000, 45_000)),
        )
        .await?;

    let state = self
      .0
      .state()
      .borrow()
      .tasks()
      .get(&task)
      .context(tool_error::TaskNotOwned { task })?
      .state
      .clone();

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

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture};

  #[tokio::test]
  async fn delegate() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let tool = DelegateTask(fixture.orchestrator.clone());

    let delegate = || {
      call(
        &tool,
        caller.clone(),
        serde_json::json!({
          "request_id": "baz",
          "task": "bar",
          "wait": true,
          "workspace": "shared",
        }),
      )
    };

    let first = delegate().await.unwrap();

    assert_eq!(delegate().await.unwrap(), first);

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
      call(
        &tool,
        caller,
        serde_json::json!({"task": "bar", "harness": "BAD"}),
      )
      .await
      .unwrap_err(),
      "invalid harness name `BAD`",
    );
  }
}

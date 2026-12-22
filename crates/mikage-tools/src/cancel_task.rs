use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {
  #[schemars(
    description = "A task id returned by delegate_task.",
    with = "String"
  )]
  task_id: TaskId,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Output {
  status: String,
  task_id: String,
}

pub(crate) struct CancelTask(pub(crate) Gate);

impl TypedTool for CancelTask {
  const DESCRIPTION: &'static str = "Cancel a task started with delegate_task, \
    along with any tasks it started.";

  const DIRECT: bool = true;

  const NAME: &'static str = "cancel_task";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  fn annotations() -> Option<ToolAnnotations> {
    Some(ToolAnnotations::new().destructive(true))
  }

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Output, ToolError> {
    let task = arguments.task_id;

    self.0.cancel_task(&caller, task).await?;

    let status = self
      .0
      .state()
      .borrow()
      .tasks()
      .get(&task)
      .context(tool_error::TaskNotOwned { task })?
      .status()
      .into();

    Ok(Output {
      status,
      task_id: task.to_string(),
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture, mikage_protocol::ProjectId};

  #[tokio::test]
  async fn cancel() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let caller = parent(&fixture).await;

    let Response::Delegated { task, .. } = orchestrator
      .execute(
        None,
        Command::Delegate {
          harness: "bar".parse().unwrap(),
          parent: caller.thread,
          prompt: "wait".into(),
          title: "bar".into(),
          workspace: mikage_protocol::Workspace::Shared,
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    let tool = CancelTask(Gate::new(orchestrator));

    let arguments = serde_json::json!({"task_id": task.to_string()});

    let stranger = Caller {
      project: ProjectId::generate(),
      thread: ThreadId::generate(),
      ..caller.clone()
    };

    assert_eq!(
      call(&tool, stranger, arguments.clone()).await.unwrap_err(),
      format!("task `{task}` was not started from this thread"),
    );

    assert_eq!(
      call(&tool, caller, arguments).await.unwrap(),
      serde_json::json!({"status": "cancelled", "task_id": task.to_string()}),
    );
  }
}

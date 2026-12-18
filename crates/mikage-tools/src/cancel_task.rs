use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Arguments {
  #[schemars(description = "A task id returned by delegate_task.")]
  task_id: String,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Output {
  status: String,
  task_id: String,
}

pub struct CancelTask(pub Orchestrator);

impl CancelTask {
  async fn cancel(
    &self,
    caller: &Caller,
    arguments: Arguments,
  ) -> Result<Output, String> {
    let task = arguments
      .task_id
      .parse::<TaskId>()
      .map_err(|error| error.to_string())?;

    let owned = {
      let state = self.0.state();
      let state = state.borrow();

      state
        .tasks()
        .get(&task)
        .is_some_and(|task| descends(&state, task.parent, caller.thread))
    };

    if !owned {
      return Err(format!("task `{task}` was not started from this thread"));
    }

    self
      .0
      .cancel_task(task)
      .await
      .map_err(|error| error.to_string())?;

    Ok(Output {
      status: self.0.state().borrow().tasks()[&task].state.name().into(),
      task_id: task.to_string(),
    })
  }
}

impl Tool for CancelTask {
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

      match self.cancel(&caller, arguments).await {
        Ok(output) => success(output),
        Err(error) => failure(error),
      }
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    rmcp::model::Tool::new(
      "cancel_task",
      "Cancel a task started with delegate_task, along with any tasks it \
       started.",
      Arc::new(JsonObject::new()),
    )
    .with_input_schema::<Arguments>()
    .with_output_schema::<Output>()
    .with_annotations(ToolAnnotations::new().destructive(true))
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
    mikage_protocol::{Exposure, ProjectId, SessionId},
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
          prompt: "foo".into(),
          title: "bar".into(),
          workspace: mikage_protocol::Workspace::Shared,
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    let tool = CancelTask(orchestrator.clone());

    let arguments = object(serde_json::json!({"task_id": task.to_string()}));

    let stranger = Caller {
      project: ProjectId::generate(),
      thread: ThreadId::generate(),
      ..caller.clone()
    };

    assert_eq!(
      tool.call(stranger, arguments.clone()).await.content[0]
        .as_text()
        .unwrap()
        .text,
      format!("task `{task}` was not started from this thread"),
    );

    assert_eq!(
      tool
        .call(caller, arguments)
        .await
        .structured_content
        .unwrap(),
      serde_json::json!({"status": "cancelled", "task_id": task.to_string()}),
    );
  }
}

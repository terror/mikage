use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Delivery {
  Interrupt,
  #[default]
  Queue,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Arguments {
  #[serde(default)]
  #[schemars(
    description = "queue: run after the thread's current turn. interrupt: \
                   stop the current turn, then run this."
  )]
  delivery: Delivery,
  #[schemars(description = "The message to send.")]
  message: String,
  #[schemars(
    description = "Optional key that makes retries safe: a second call with \
                   the same request_id sends nothing new."
  )]
  request_id: Option<String>,
  #[schemars(
    description = "A thread started from this thread, or this thread's \
                   parent."
  )]
  thread_id: String,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
struct Output {
  run_id: String,
  status: String,
  thread_id: String,
}

pub struct SendMessage(pub Orchestrator);

impl SendMessage {
  async fn send(
    &self,
    caller: &Caller,
    arguments: Arguments,
  ) -> Result<Output, String> {
    let thread = arguments
      .thread_id
      .parse::<ThreadId>()
      .map_err(|error| error.to_string())?;

    let (allowed, busy) = {
      let state = self.0.state();
      let state = state.borrow();

      let parent = state
        .threads()
        .get(&caller.thread)
        .and_then(|thread| thread.parent);

      let allowed = state
        .threads()
        .get(&thread)
        .is_some_and(|target| target.project == caller.project)
        && (Some(thread) == parent
          || (thread != caller.thread
            && descends(&state, thread, caller.thread)));

      let busy = state.runs().values().any(|run| {
        run.thread == thread
          && matches!(run.state, RunState::Queued | RunState::Running)
      });

      (allowed, busy)
    };

    if !allowed {
      return Err(format!(
        "thread `{thread}` is not a thread started from this thread or \
         its parent"
      ));
    }

    let command = arguments.request_id.map(|request| {
      CommandId::derive(&[
        &caller.session.to_string(),
        "send_message",
        &request,
      ])
    });

    let response = self
      .0
      .execute(
        command,
        Command::Message {
          from: caller.thread,
          interrupt: arguments.delivery == Delivery::Interrupt,
          text: arguments.message,
          thread,
        },
      )
      .await
      .map_err(|error| error.to_string())?;

    let Response::RunQueued { run } = response else {
      return Err(format!("unexpected response: {response:?}"));
    };

    Ok(Output {
      run_id: run.to_string(),
      status: if busy && arguments.delivery == Delivery::Queue {
        "queued"
      } else {
        "starting"
      }
      .into(),
      thread_id: thread.to_string(),
    })
  }
}

impl Tool for SendMessage {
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

      match self.send(&caller, arguments).await {
        Ok(output) => success(output),
        Err(error) => failure(error),
      }
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    rmcp::model::Tool::new(
      "send_message",
      "Send a message to a thread started from this thread, such as a \
       follow-up for a delegated task, or report back to this thread's \
       parent. The message runs as a new turn in that thread.",
      Arc::new(JsonObject::new()),
    )
    .with_input_schema::<Arguments>()
    .with_output_schema::<Output>()
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{Exposure, ProjectId, SessionId, Workspace},
  };

  #[tokio::test]
  async fn send() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let parent = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let Response::Delegated { run, thread, .. } = orchestrator
      .execute(
        None,
        Command::Delegate {
          harness: "bar".parse().unwrap(),
          parent,
          prompt: "foo".into(),
          title: "bar".into(),
          workspace: Workspace::Shared,
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    orchestrator
      .state()
      .wait_for(|state| state.runs()[&run].state == RunState::Running)
      .await
      .unwrap();

    let caller = Caller {
      exposure: Exposure::Direct,
      harness: "bar".parse().unwrap(),
      project,
      session: SessionId::generate(),
      thread: parent,
    };

    let tool = SendMessage(orchestrator.clone());

    let call = |caller: Caller, thread: ThreadId| {
      tool.call(
        caller,
        serde_json::from_value(serde_json::json!({
          "message": "baz",
          "thread_id": thread.to_string(),
        }))
        .unwrap(),
      )
    };

    let output = call(caller.clone(), thread)
      .await
      .structured_content
      .unwrap();

    assert_eq!(
      output,
      serde_json::json!({
        "run_id": output["run_id"],
        "status": "queued",
        "thread_id": thread.to_string(),
      }),
    );

    let stranger = Caller {
      project: ProjectId::generate(),
      thread: ThreadId::generate(),
      ..caller.clone()
    };

    assert_eq!(
      call(stranger, thread).await.content[0]
        .as_text()
        .unwrap()
        .text,
      format!(
        "thread `{thread}` is not a thread started from this thread or its \
         parent"
      ),
    );

    orchestrator.cancel(run).await.unwrap();
  }
}

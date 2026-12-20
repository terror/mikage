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
pub struct Arguments {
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
                   parent.",
    with = "String"
  )]
  thread_id: ThreadId,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub struct Output {
  run_id: String,
  status: String,
  thread_id: String,
}

pub struct SendMessage(pub Orchestrator);

impl TypedTool for SendMessage {
  const DESCRIPTION: &'static str = "Send a message to a thread started from \
    this thread, such as a follow-up for a delegated task, or report back \
    to this thread's parent. The message runs as a new turn in that thread.";

  const NAME: &'static str = "send_message";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Output, ToolError> {
    let thread = arguments.thread_id;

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

    ensure!(allowed, tool_error::ThreadNotRelated { thread });

    let response = self
      .0
      .execute(
        command::<Self>(&caller, arguments.request_id),
        Command::Message {
          from: caller.thread,
          interrupt: arguments.delivery == Delivery::Interrupt,
          text: arguments.message,
          thread,
        },
      )
      .await?;

    let Response::RunQueued { run } = response else {
      return tool_error::UnexpectedResponse { response }.fail();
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

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_orchestration::Fixture,
    mikage_protocol::{ProjectId, Workspace},
  };

  #[tokio::test]
  async fn send() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let caller = parent(&fixture).await;

    let Response::Delegated { run, thread, .. } = orchestrator
      .execute(
        None,
        Command::Delegate {
          harness: "bar".parse().unwrap(),
          parent: caller.thread,
          prompt: "wait".into(),
          title: "bar".into(),
          workspace: Workspace::Shared,
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    fixture
      .wait(|state| state.runs()[&run].state == RunState::Running)
      .await;

    let tool = SendMessage(orchestrator.clone());

    let send = |caller: Caller, thread: ThreadId| {
      call(
        &tool,
        caller,
        serde_json::json!({
          "message": "baz",
          "thread_id": thread.to_string(),
        }),
      )
    };

    let output = send(caller.clone(), thread).await.unwrap();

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
      send(stranger, thread).await.unwrap_err(),
      format!(
        "thread `{thread}` is not a thread started from this thread or its \
         parent"
      ),
    );

    orchestrator.cancel(run).await.unwrap();
  }
}

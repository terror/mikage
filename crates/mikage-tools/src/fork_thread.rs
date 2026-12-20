use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
  #[schemars(
    description = "Fork from this run's response. Omit for the thread's \
                   latest finished run.",
    with = "Option<String>"
  )]
  run_id: Option<RunId>,
  #[schemars(
    description = "A thread id in this project, from list_threads. Omit for \
                   this thread.",
    with = "Option<String>"
  )]
  thread_id: Option<ThreadId>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub struct Output {
  thread_id: String,
}

pub struct ForkThread(pub Orchestrator);

impl TypedTool for ForkThread {
  const DESCRIPTION: &'static str = "Fork a thread in this project into a \
    new thread that starts with its conversation up to a finished response, \
    with the same harness and options and its own worktree at that \
    response's checkpoint. No turn runs in the fork until it gets a prompt.";

  const NAME: &'static str = "fork_thread";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Output, ToolError> {
    let thread = arguments.thread_id.unwrap_or(caller.thread);

    ensure!(
      self
        .0
        .state()
        .borrow()
        .threads()
        .get(&thread)
        .is_some_and(|thread| thread.project == caller.project),
      tool_error::ThreadNotFound {
        id: thread.to_string(),
      },
    );

    let response = self
      .0
      .execute(
        None,
        Command::ForkThread {
          run: arguments.run_id,
          thread,
        },
      )
      .await?;

    let Response::ThreadCreated { thread } = response else {
      return tool_error::UnexpectedResponse { response }.fail();
    };

    Ok(Output {
      thread_id: thread.to_string(),
    })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture, mikage_protocol::ProjectId};

  #[tokio::test]
  async fn fork() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let tool = ForkThread(fixture.orchestrator.clone());

    let stranger = Caller {
      project: ProjectId::generate(),
      ..caller.clone()
    };

    assert_eq!(
      call(&tool, stranger, serde_json::json!({}))
        .await
        .unwrap_err(),
      format!("no thread or task `{}`", caller.thread),
    );

    let run = fixture
      .orchestrator
      .send(
        CommandId::generate(),
        caller.thread,
        "foo".parse().unwrap(),
        "baz".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    fixture
      .wait(|state| !state.runs()[&run].state.is_active())
      .await;

    let output = call(&tool, caller.clone(), serde_json::json!({}))
      .await
      .unwrap();

    let fork = output["thread_id"]
      .as_str()
      .unwrap()
      .parse::<ThreadId>()
      .unwrap();

    assert_eq!(output, serde_json::json!({ "thread_id": fork.to_string() }));

    assert_eq!(
      fixture.orchestrator.state().borrow().threads()[&fork]
        .fork
        .as_ref()
        .unwrap()
        .thread,
      caller.thread,
    );
  }
}

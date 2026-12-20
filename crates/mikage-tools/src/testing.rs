use {
  super::*,
  mikage_mcp::Tool,
  mikage_orchestration::Fixture,
  mikage_protocol::{Exposure, ProjectId, SessionId},
  serde_json::Value,
};

pub(crate) async fn call(
  tool: &impl Tool,
  caller: Caller,
  arguments: Value,
) -> Result<Value, String> {
  let result = tool
    .call(caller, serde_json::from_value(arguments).unwrap())
    .await;

  match result.is_error {
    Some(true) => Err(result.content[0].as_text().unwrap().text.clone()),
    _ => Ok(result.structured_content.unwrap()),
  }
}

pub(crate) fn caller(project: ProjectId, thread: ThreadId) -> Caller {
  Caller {
    exposure: Exposure::Direct,
    harness: "foo".parse().unwrap(),
    project,
    session: SessionId::generate(),
    thread,
  }
}

pub(crate) async fn parent(fixture: &Fixture) -> Caller {
  let orchestrator = &fixture.orchestrator;

  let project = orchestrator
    .open_project(&fixture.repository)
    .await
    .unwrap();

  caller(
    project,
    orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap(),
  )
}

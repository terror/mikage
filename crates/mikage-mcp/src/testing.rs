use super::*;

pub(crate) struct Fake(
  pub(crate) &'static str,
  pub(crate) &'static str,
  pub(crate) bool,
);

impl Tool for Fake {
  fn call(
    &self,
    caller: Caller,
    arguments: JsonObject,
  ) -> BoxFuture<'_, CallToolResult> {
    Box::pin(async move {
      CallToolResult::success(vec![ContentBlock::text(format!(
        "{} {} {}",
        self.0,
        caller.thread,
        Value::Object(arguments),
      ))])
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    rmcp::model::Tool::new(self.0, self.1, Arc::new(JsonObject::new()))
  }

  fn direct(&self) -> bool {
    self.2
  }
}

pub(crate) fn caller(exposure: Exposure) -> Caller {
  Caller {
    exposure,
    harness: "foo".parse().unwrap(),
    project: ProjectId::generate(),
    session: SessionId::generate(),
    thread: ThreadId::generate(),
  }
}

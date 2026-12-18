use super::*;

pub trait Tool: Send + Sync + 'static {
  fn call(
    &self,
    caller: Caller,
    arguments: JsonObject,
  ) -> BoxFuture<'_, CallToolResult>;

  fn definition(&self) -> rmcp::model::Tool;

  fn direct(&self) -> bool {
    false
  }
}

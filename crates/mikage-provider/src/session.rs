use super::*;

pub trait Session: Send + Sync {
  fn capabilities(&self) -> &Capabilities;

  fn close(&self) -> BoxFuture<'_, ()>;

  fn configure(
    &self,
    option: String,
    value: String,
  ) -> BoxFuture<'_, Result<Vec<ConfigOption>>>;

  fn interrupt(&self, run: RunId) -> Result;

  fn respond(
    &self,
    request: ApprovalId,
    response: ApprovalResponse,
  ) -> BoxFuture<'_, Result>;

  fn start_turn(&self, turn: TurnInput) -> Result;

  fn steer(&self, run: RunId, turn: TurnInput) -> Result;
}

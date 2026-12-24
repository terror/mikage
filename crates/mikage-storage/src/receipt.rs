use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Receipt {
  pub command: CommandId,
  pub response: String,
}

impl Receipt {
  #[must_use]
  pub fn new(command: CommandId, response: &Response) -> Self {
    debug_assert!(
      ResponseKind::from(response).kept(),
      "{response:?} is not kept in receipts",
    );

    Self {
      command,
      response: serde_json::to_string(response).unwrap(),
    }
  }
}

use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Receipt {
  pub command: CommandId,
  pub response: String,
}

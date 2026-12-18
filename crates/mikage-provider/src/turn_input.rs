use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct TurnInput {
  pub run: RunId,
  pub text: String,
}

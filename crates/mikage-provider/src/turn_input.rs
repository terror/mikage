use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct TurnInput {
  pub handoff: Option<String>,
  pub run: RunId,
  pub text: String,
}

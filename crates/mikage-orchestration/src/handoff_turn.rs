use super::*;

#[derive(Serialize)]
pub(crate) struct HandoffTurn<'a> {
  pub(crate) messages: Vec<&'a str>,
  pub(crate) prompt: &'a str,
}

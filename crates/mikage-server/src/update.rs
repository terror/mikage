use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Update {
  pub session: SessionId,
  pub update: v1::SessionUpdate,
}

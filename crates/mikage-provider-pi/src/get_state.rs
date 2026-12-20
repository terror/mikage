use super::*;

#[derive(Serialize)]
pub(crate) struct GetState;

impl PiCommand for GetState {
  const NAME: &'static str = "get_state";

  type Response = State;
}

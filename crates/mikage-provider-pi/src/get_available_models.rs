use super::*;

#[derive(Serialize)]
pub(crate) struct GetAvailableModels;

impl PiCommand for GetAvailableModels {
  const NAME: &'static str = "get_available_models";

  type Response = Models;
}

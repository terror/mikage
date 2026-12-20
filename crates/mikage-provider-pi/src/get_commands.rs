use super::*;

#[derive(Serialize)]
pub(crate) struct GetCommands;

impl PiCommand for GetCommands {
  const NAME: &'static str = "get_commands";

  type Response = Commands;
}

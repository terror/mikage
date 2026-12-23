use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Completion<'a> {
  Btw,
  Clear,
  Command(&'a SlashCommand),
  File(&'a str),
  Side,
}

impl<'a> Completion<'a> {
  pub(crate) fn name(self) -> &'a str {
    match self {
      Self::Btw => "btw",
      Self::Clear => "clear",
      Self::Command(command) => &command.name,
      Self::File(path) => path,
      Self::Side => "side",
    }
  }
}

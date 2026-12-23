use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Completion<'a> {
  Clear,
  Command(&'a SlashCommand),
  File(&'a str),
}

impl<'a> Completion<'a> {
  pub(crate) fn name(self) -> &'a str {
    match self {
      Self::Clear => "clear",
      Self::Command(command) => &command.name,
      Self::File(path) => path,
    }
  }
}

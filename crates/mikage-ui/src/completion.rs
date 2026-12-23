use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Completion<'a> {
  Builtin(Builtin),
  Command(&'a SlashCommand),
  File(&'a str),
}

impl<'a> Completion<'a> {
  pub(crate) fn name(self) -> &'a str {
    match self {
      Self::Builtin(builtin) => builtin.spec().name,
      Self::Command(command) => &command.name,
      Self::File(path) => path,
    }
  }
}

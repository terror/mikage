use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Completion<'a> {
  Command(&'a SlashCommand),
  File(&'a str),
}

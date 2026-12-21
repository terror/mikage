use super::*;

#[derive(Debug)]
pub(crate) enum Popover {
  Commit { message: TextEdit, push: bool },
  Permissions,
  Picker(Picker),
}

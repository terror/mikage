use super::*;

#[derive(Debug)]
pub(crate) enum Popover {
  Commit { message: TextEdit, publish: Publish },
  Permissions,
  Picker(Picker),
}

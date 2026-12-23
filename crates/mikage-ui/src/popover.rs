use super::*;

#[derive(Debug)]
pub(crate) enum Popover {
  Permissions,
  Picker(Picker),
  Placement,
}

use super::*;

#[derive(Debug)]
pub(crate) enum Popover {
  Git,
  Permissions,
  Picker(Picker),
  Placement,
}

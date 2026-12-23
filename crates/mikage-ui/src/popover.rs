use super::*;

#[derive(Debug)]
pub(crate) enum Popover {
  Branches(BranchPicker),
  Git,
  Permissions,
  Picker(Picker),
  Placement,
}

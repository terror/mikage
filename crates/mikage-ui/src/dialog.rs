use super::*;

#[derive(Debug)]
pub(crate) enum Dialog {
  AddProvider(AddProvider),
  Confirm(Confirm),
  Rewind(RunId),
}

use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
#[expect(clippy::struct_excessive_bools)]
pub(crate) struct Cell {
  pub(crate) bg: Option<Ink>,
  pub(crate) bold: bool,
  pub(crate) dim: bool,
  pub(crate) fg: Option<Ink>,
  pub(crate) inverse: bool,
  pub(crate) italic: bool,
  pub(crate) spacer: bool,
  pub(crate) text: String,
  pub(crate) underline: bool,
}

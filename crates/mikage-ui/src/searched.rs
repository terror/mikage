#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Searched {
  Diff,
  #[default]
  Thread,
}

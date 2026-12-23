#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Searched {
  Diff,
  Terminal(u32),
  #[default]
  Thread,
}

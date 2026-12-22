#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Wake {
  Hold,
  Once,
  Stuck,
}

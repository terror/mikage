#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Link {
  Offline,
  Pending,
  Unreachable,
}

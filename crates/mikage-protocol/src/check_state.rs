#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckState {
  Failing,
  Passing,
  Pending,
}

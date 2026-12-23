#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Updates {
  Checked,
  Checking,
  #[default]
  Idle,
}

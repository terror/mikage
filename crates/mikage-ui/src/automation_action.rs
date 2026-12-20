#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum AutomationAction {
  Delete,
  Pause,
  Resume,
  Run,
}

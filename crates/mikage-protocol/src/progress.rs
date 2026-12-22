#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Progress {
  Done,
  Failed,
  Idle,
  Paused,
  Stopped,
  Waiting,
  Working,
}

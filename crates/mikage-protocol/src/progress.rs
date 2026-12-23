#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Progress {
  Done,
  Failed,
  Idle,
  Limited,
  Paused,
  Stopped,
  Waiting,
  Working,
}

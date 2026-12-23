#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Settled {
  Close,
  NotMine,
  Stay,
}

use super::*;

pub(crate) struct Stream {
  pub(crate) dirty: BTreeSet<usize>,
  pub(crate) session: SessionId,
  pub(crate) transcript: Transcript,
}

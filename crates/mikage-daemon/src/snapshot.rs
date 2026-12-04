use super::*;

pub(crate) struct Snapshot {
  pub(crate) data: Vec<u8>,
  pub(crate) offset: u64,
  pub(crate) size: Size,
}

use super::*;

#[derive(Debug, Default)]
pub(crate) enum State {
  Block {
    block: Block,
    guard: Vec<u8>,
  },
  #[default]
  Idle,
  Seal {
    guard: Vec<u8>,
  },
}

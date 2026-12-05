#[derive(Debug, PartialEq)]
pub struct Block {
  pub flags: u64,
  pub output: Vec<Vec<u8>>,
  pub success: bool,
}

impl Block {
  pub(crate) fn control(&self) -> bool {
    self.flags & 1 == 1
  }
}

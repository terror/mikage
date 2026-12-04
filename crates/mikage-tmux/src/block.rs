#[derive(Debug, PartialEq)]
pub struct Block {
  pub flags: u64,
  pub output: Vec<Vec<u8>>,
  pub success: bool,
}

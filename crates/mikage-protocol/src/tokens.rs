use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize,
)]
pub struct Tokens {
  pub cache_read: u64,
  pub cache_write: u64,
  pub input: u64,
  pub output: u64,
  pub reasoning: u64,
}

impl Tokens {
  #[must_use]
  pub fn total(self) -> u64 {
    self.input + self.cache_read + self.cache_write + self.output
  }
}

impl AddAssign for Tokens {
  fn add_assign(&mut self, other: Self) {
    self.cache_read += other.cache_read;
    self.cache_write += other.cache_write;
    self.input += other.input;
    self.output += other.output;
    self.reasoning += other.reasoning;
  }
}

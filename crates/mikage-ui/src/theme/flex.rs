use super::*;

pub(crate) trait Flex {
  fn flex_h(self) -> Self;

  fn flex_w(self) -> Self;
}

impl Flex for El {
  fn flex_h(self) -> Self {
    self.grow(1.0).shrink().min_h(0.0)
  }

  fn flex_w(self) -> Self {
    self.grow(1.0).shrink().min_w(0.0)
  }
}

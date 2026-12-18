use super::*;

pub(crate) trait Elevate {
  fn elevate(self, shadows: &[Shadow]) -> Self;
}

impl Elevate for El {
  fn elevate(self, shadows: &[Shadow]) -> Self {
    shadows
      .iter()
      .filter(|shadow| **shadow != Shadow::default())
      .copied()
      .fold(self, El::box_shadow)
  }
}

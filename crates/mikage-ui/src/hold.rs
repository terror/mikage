#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Hold {
  Hinting,
  Pressed(f64),
  #[default]
  Released,
}

impl Hold {
  pub(crate) const DELAY: f64 = 0.2;

  pub(crate) fn tick(self, clock: f64) -> Self {
    match self {
      Self::Pressed(due) if due <= clock => Self::Hinting,
      Self::Hinting | Self::Pressed(_) | Self::Released => self,
    }
  }
}

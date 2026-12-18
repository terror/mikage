use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ButtonSize {
  Lg,
  Md,
  Sm,
}

impl ButtonSize {
  pub(crate) fn font(self) -> TextStyle {
    match self {
      Self::Lg | Self::Md => typography::UI_STRONG,
      Self::Sm => typography::LABEL,
    }
  }

  pub(crate) fn height(self) -> f32 {
    match self {
      Self::Lg => 36.0,
      Self::Md => 28.0,
      Self::Sm => 24.0,
    }
  }

  pub(crate) fn padding(self) -> f32 {
    match self {
      Self::Lg => 18.0,
      Self::Md => space::SPACE_3,
      Self::Sm => space::SPACE_2_5,
    }
  }
}

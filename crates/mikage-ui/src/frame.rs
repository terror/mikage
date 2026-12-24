use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Frame {
  Narrow { sheet: Visibility, width: f32 },
  Wide { width: f32 },
}

impl Frame {
  pub(crate) fn fit(self, width: f32) -> Self {
    if width >= sidebar::NARROW {
      return Self::Wide { width };
    }

    Self::Narrow {
      sheet: self.sheet(),
      width,
    }
  }

  pub(crate) fn narrow(self) -> bool {
    match self {
      Self::Narrow { .. } => true,
      Self::Wide { .. } => false,
    }
  }

  pub(crate) fn put_away(self) -> Self {
    match self {
      Self::Narrow { width, .. } => Self::Narrow {
        sheet: Visibility::Hidden,
        width,
      },
      wide @ Self::Wide { .. } => wide,
    }
  }

  pub(crate) fn sheet(self) -> Visibility {
    match self {
      Self::Narrow { sheet, .. } => sheet,
      Self::Wide { .. } => Visibility::Hidden,
    }
  }

  pub(crate) fn width(self) -> f32 {
    match self {
      Self::Narrow { width, .. } | Self::Wide { width } => width,
    }
  }
}

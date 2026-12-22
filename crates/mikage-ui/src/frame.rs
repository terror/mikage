use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Frame {
  Narrow { sheet: Visibility },
  Wide,
}

impl Frame {
  pub(crate) fn fit(self, width: f32) -> Self {
    if width >= sidebar::NARROW {
      return Self::Wide;
    }

    Self::Narrow {
      sheet: self.sheet(),
    }
  }

  pub(crate) fn narrow(self) -> bool {
    match self {
      Self::Narrow { .. } => true,
      Self::Wide => false,
    }
  }

  pub(crate) fn put_away(self) -> Self {
    match self {
      Self::Narrow { .. } => Self::Narrow {
        sheet: Visibility::Hidden,
      },
      Self::Wide => Self::Wide,
    }
  }

  pub(crate) fn sheet(self) -> Visibility {
    match self {
      Self::Narrow { sheet } => sheet,
      Self::Wide => Visibility::Hidden,
    }
  }
}

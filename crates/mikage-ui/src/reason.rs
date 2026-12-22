use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reason {
  Lost,
  Newer,
  Older,
}

impl From<Skew> for Reason {
  fn from(skew: Skew) -> Self {
    match skew {
      Skew::Newer => Self::Newer,
      Skew::Older => Self::Older,
    }
  }
}

impl Reason {
  pub(crate) fn text(self) -> &'static str {
    match self {
      Self::Lost => "Lost connection to the mikage server.",
      Self::Newer => {
        "The mikage server is a newer build than this app. Update the app to \
         connect."
      }
      Self::Older => {
        "The mikage server is an older build than this app. Restart it to \
         connect."
      }
    }
  }
}

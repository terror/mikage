#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Boot {
  Connecting,
  Starting,
}

impl Boot {
  pub(crate) fn word(self) -> &'static str {
    match self {
      Self::Connecting => "Connecting…",
      Self::Starting => "Starting mikage…",
    }
  }
}

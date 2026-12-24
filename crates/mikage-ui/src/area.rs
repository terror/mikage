#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Area {
  General,
  Navigation,
  Threads,
}

impl Area {
  pub(crate) const ALL: [Self; 3] =
    all![Self::Navigation, Self::Threads, Self::General];

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::General => "General",
      Self::Navigation => "Navigation",
      Self::Threads => "Threads",
    }
  }
}

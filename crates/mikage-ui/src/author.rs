#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Author {
  Agent,
  You,
}

impl Author {
  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Agent => "Agent",
      Self::You => "You",
    }
  }
}

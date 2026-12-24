#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum McpKind {
  #[default]
  Command,
  Url,
}

impl McpKind {
  pub(crate) const ALL: [Self; 2] = all![Self::Command, Self::Url];

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Command => "Command",
      Self::Url => "URL",
    }
  }
}

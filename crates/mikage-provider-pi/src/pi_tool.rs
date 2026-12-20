use super::*;

#[derive(Clone, Copy, Debug, EnumString, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum PiTool {
  Bash,
  Edit,
  Find,
  Grep,
  Ls,
  Read,
  Write,
}

impl PiTool {
  pub(crate) fn kind(self) -> ToolKind {
    match self {
      Self::Bash => ToolKind::Execute,
      Self::Edit | Self::Write => ToolKind::Edit,
      Self::Find | Self::Grep | Self::Ls => ToolKind::Search,
      Self::Read => ToolKind::Read,
    }
  }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Surface {
  #[default]
  Diff,
  File,
}

impl Surface {
  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Diff => "inspector-files",
      Self::File => "inspector-file",
    }
  }
}

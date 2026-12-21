use super::*;

#[derive(Debug, Default)]
pub(crate) struct CommandPalette {
  pub(crate) choice: Highlight,
  pub(crate) page: Option<Page>,
  pub(crate) query: TextEdit,
}

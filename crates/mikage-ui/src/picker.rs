use super::*;

#[derive(Debug, Default)]
pub(crate) struct Picker {
  pub(crate) more: bool,
  pub(crate) pick: Highlight,
  pub(crate) rail: Rail,
  pub(crate) search: TextEdit,
}

impl Picker {
  pub(crate) const MORE: &str = "picker-more";

  pub(crate) fn favorites(&self) -> bool {
    self.rail == Rail::Favorites && self.search.text.trim().is_empty()
  }
}

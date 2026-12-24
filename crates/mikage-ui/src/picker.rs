use super::*;

#[derive(Debug)]
pub(crate) struct Picker {
  pub(crate) at: Selection,
  pub(crate) more: bool,
  pub(crate) pick: Highlight,
  pub(crate) rail: Rail,
  pub(crate) search: TextEdit,
}

impl Picker {
  pub(crate) const FIELD: &str = "model-search";

  pub(crate) const MORE: &str = "picker-more";

  pub(crate) fn favorites(&self) -> bool {
    self.rail == Rail::Favorites && self.search.text.trim().is_empty()
  }

  pub(crate) fn new(at: Selection) -> Self {
    Self {
      at,
      more: false,
      pick: Highlight::default(),
      rail: Rail::default(),
      search: TextEdit::default(),
    }
  }
}

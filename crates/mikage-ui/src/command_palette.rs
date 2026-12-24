use super::*;

#[derive(Debug, Default)]
pub(crate) struct CommandPalette {
  pub(crate) choice: Highlight,
  pub(crate) mentions: Vec<Mention>,
  pub(crate) page: Option<Page>,
  pub(crate) passages: Option<Passages>,
  pub(crate) query: TextEdit,
}

impl CommandPalette {
  pub(crate) const FIELD: &str = "palette-input";

  const SEARCHED: usize = 3;

  pub(crate) fn matches(&self, text: &str) -> bool {
    let query = self.query.text.trim();

    query.is_empty() || !Fold::default().find(text, query).is_empty()
  }

  pub(crate) fn searched(&self) -> Option<&str> {
    let query = self.query.text.trim();

    (self.page.is_none() && query.chars().count() >= Self::SEARCHED)
      .then_some(query)
  }
}

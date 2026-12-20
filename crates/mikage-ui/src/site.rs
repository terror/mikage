use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Site {
  pub(crate) key: String,
  pub(crate) markdown: bool,
  pub(crate) opens: Vec<String>,
  pub(crate) text: String,
  pub(crate) window: Option<(Range<usize>, String)>,
}

impl Site {
  pub(crate) fn markdown(key: String, text: &str, opens: Vec<String>) -> Self {
    Self {
      key,
      markdown: true,
      opens,
      text: text.to_owned(),
      window: None,
    }
  }

  pub(crate) fn text(key: String, text: &str, opens: Vec<String>) -> Self {
    Self {
      key,
      markdown: false,
      opens,
      text: text.to_owned(),
      window: None,
    }
  }
}

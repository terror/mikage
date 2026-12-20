use super::*;

pub(crate) struct Tree(Value);

impl Tree {
  pub(crate) fn new(value: Value) -> Self {
    Self(value)
  }

  pub(crate) fn texts(&self, key: &str) -> Vec<String> {
    self.0["elements"]
      .as_array()
      .unwrap()
      .iter()
      .filter(|element| {
        element["path"]
          .as_str()
          .unwrap()
          .split('/')
          .any(|segment| segment == key)
      })
      .filter_map(|element| element["text"].as_str())
      .map(|text| {
        text
          .chars()
          .filter(|c| !('\u{2066}'..='\u{2069}').contains(c))
          .collect::<String>()
      })
      .collect()
  }

  pub(crate) fn transcript(&self) -> Vec<String> {
    let stamps = self.texts("stamp");

    self
      .texts("transcript")
      .into_iter()
      .filter(|text| !stamps.contains(text))
      .collect()
  }
}

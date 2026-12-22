use super::*;

#[derive(Deserialize, Serialize)]
pub(crate) struct View {
  number: u64,
  state: String,
  title: String,
  pub(crate) url: String,
}

impl View {
  pub(crate) fn new(title: &str) -> Self {
    Self {
      number: 1,
      state: "OPEN".into(),
      title: title.into(),
      url: "https://github.com/foo/bar/pull/1".into(),
    }
  }
}

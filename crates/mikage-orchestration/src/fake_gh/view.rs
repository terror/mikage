use super::*;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct View {
  pub(crate) is_draft: bool,
  number: u64,
  pub(crate) review_decision: String,
  pub(crate) state: String,
  pub(crate) status_check_rollup: Vec<Value>,
  title: String,
  pub(crate) url: String,
}

impl View {
  pub(crate) fn new(title: &str) -> Self {
    Self {
      is_draft: false,
      number: 1,
      review_decision: String::new(),
      state: "OPEN".into(),
      status_check_rollup: Vec::new(),
      title: title.into(),
      url: "https://github.com/foo/bar/pull/1".into(),
    }
  }
}

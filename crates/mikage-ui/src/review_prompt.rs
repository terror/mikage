use super::*;

#[derive(Serialize)]
pub(crate) struct ReviewPrompt<'a> {
  pub(crate) diff: String,
  pub(crate) label: String,
  pub(crate) path: &'a str,
  pub(crate) text: &'a str,
}

impl Template for ReviewPrompt<'_> {
  const NAME: &'static str = "review-comment.txt";
}

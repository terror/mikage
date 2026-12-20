use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum PromptTextError {
  #[snafu(display(
    "prompt is {length} characters; the limit is {}",
    PromptText::MAX
  ))]
  TooLong { length: usize },
}

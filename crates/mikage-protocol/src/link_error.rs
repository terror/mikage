use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum LinkError {
  #[snafu(display("link is not percent-encoded UTF-8"))]
  Encoding,
  #[snafu(display("linked prompt has only hidden characters"))]
  Hidden,
  #[snafu(display(
    "linked prompt is {length} characters; the limit is {}",
    LinkedPrompt::MAX
  ))]
  Long { length: usize },
  #[snafu(display("link has no prompt"))]
  Prompt,
  #[snafu(display("not a mikage link"))]
  Scheme,
  #[snafu(display("invalid thread id `{id}`"))]
  Thread { id: String },
  #[snafu(display("unknown link `{path}`"))]
  Unknown { path: String },
}

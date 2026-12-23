use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum CloneUrlError {
  #[snafu(display("invalid clone URL `{url}`"))]
  Invalid { url: String },
}

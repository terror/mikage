use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum CloneUrlError {
  #[snafu(display(
    "Remove the credentials from the clone URL and use a Git credential \
     helper instead."
  ))]
  Credentials,
  #[snafu(display("invalid clone URL `{url}`"))]
  Invalid { url: String },
  #[snafu(display(
    "Remove the password from the clone URL and use a Git credential helper \
     instead."
  ))]
  Password,
}

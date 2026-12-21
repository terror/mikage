use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("`{version}` is already in `{CHANGELOG}`"))]
  Exists { version: String },
  #[snafu(display("`{line}` is not a commit"))]
  Log { line: String },
  #[snafu(display("failed to read `{CHANGELOG}`"))]
  Read { source: io::Error },
  #[snafu(display("failed to run `{command}`"))]
  Spawn { command: String, source: io::Error },
  #[snafu(display("`{command}` failed with {status}"))]
  Status { command: String, status: ExitStatus },
  #[snafu(display("`{command}` printed invalid UTF-8"))]
  Utf8 {
    command: String,
    source: FromUtf8Error,
  },
  #[snafu(display("failed to write `{CHANGELOG}`"))]
  Write { source: io::Error },
}

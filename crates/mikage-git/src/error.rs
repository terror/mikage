use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("failed to invoke `git {command}`"))]
  GitInvoke {
    backtrace: Option<Backtrace>,
    command: String,
    source: io::Error,
  },
  #[snafu(display("`git {command}` failed: {stderr}"))]
  GitStatus {
    backtrace: Option<Backtrace>,
    command: String,
    stderr: String,
  },
  #[snafu(display("`git {command}` output is not valid UTF-8"))]
  GitUtf8 {
    backtrace: Option<Backtrace>,
    command: String,
    source: FromUtf8Error,
  },
}

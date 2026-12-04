use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("malformed control mode line `{}`", line.escape_ascii()))]
  Parse {
    backtrace: Option<Backtrace>,
    line: Vec<u8>,
  },
}

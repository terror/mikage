use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("invalid identifier `{identifier}`"))]
  Identifier {
    backtrace: Option<Backtrace>,
    identifier: String,
  },
  #[snafu(display("invalid size `{size}`"))]
  Size {
    backtrace: Option<Backtrace>,
    size: String,
  },
}

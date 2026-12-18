use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(transparent)]
  Acp {
    backtrace: Option<Backtrace>,
    source: mikage_acp::Error,
  },
  #[snafu(display("unsupported protocol version `{actual}`"))]
  UnsupportedProtocolVersion {
    actual: ProtocolVersion,
    backtrace: Option<Backtrace>,
  },
}

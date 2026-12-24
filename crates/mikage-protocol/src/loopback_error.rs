use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum LoopbackError {
  #[snafu(transparent)]
  Address { source: AddrParseError },
  #[snafu(display(
    "refusing to listen on `{address}`, which other machines can reach: use \
     a loopback address such as `127.0.0.1`"
  ))]
  Remote { address: SocketAddr },
}

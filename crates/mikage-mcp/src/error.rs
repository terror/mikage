use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("failed to bind MCP listener to `{address}`"))]
  Bind {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to connect to MCP server at `{url}`"))]
  Connect {
    backtrace: Option<Backtrace>,
    source: Box<rmcp::service::ClientInitializeError>,
    url: String,
  },
  #[snafu(display(
    "refusing to bind MCP listener to non-loopback `{address}`"
  ))]
  NonLoopback {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
  },
  #[snafu(display("MCP bridge failed"))]
  Serve {
    backtrace: Option<Backtrace>,
    source: Box<rmcp::service::ServerInitializeError>,
  },
  #[snafu(display("MCP bridge stopped"))]
  Wait {
    backtrace: Option<Backtrace>,
    source: tokio::task::JoinError,
  },
}

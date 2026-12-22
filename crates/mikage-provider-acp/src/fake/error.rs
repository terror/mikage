use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("crashed"))]
  Crashed,
  #[snafu(display("foo"))]
  Failed,
  #[snafu(context(false), display("failed to read or write"))]
  Io { source: io::Error },
  #[snafu(context(false), display("failed to parse JSON"))]
  Json { source: serde_json::Error },
  #[snafu(display("failed to call `{tool}`"))]
  Mcp { source: BoxError, tool: String },
  #[snafu(display("the session has no {missing}"))]
  Missing { missing: &'static str },
  #[snafu(context(false), display("failed to send a message"))]
  Send { source: crate::Error },
  #[snafu(display("nobody asked for this response"))]
  UnexpectedResponse,
  #[snafu(display("unknown argument `{argument}`"))]
  UnknownArgument { argument: String },
  #[snafu(display("unknown notification `{method}`"))]
  UnknownNotification { method: String },
  #[snafu(display("unknown scenario `{prompt}`"))]
  UnknownScenario { prompt: String },
}

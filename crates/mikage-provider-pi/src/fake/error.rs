use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("foo"))]
  Failed,
  #[snafu(context(false), display("failed to read or write"))]
  Io { source: io::Error },
  #[snafu(context(false), display("failed to parse JSON"))]
  Json { source: serde_json::Error },
  #[snafu(display("unknown argument `{argument}`"))]
  UnknownArgument { argument: String },
  #[snafu(display("unknown scenario `{prompt}`"))]
  UnknownScenario { prompt: String },
}

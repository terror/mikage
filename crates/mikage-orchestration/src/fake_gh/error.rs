use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("no pull requests found for branch"))]
  NoPullRequest,
  #[snafu(display("error connecting to api.github.com"))]
  Offline,
  #[snafu(display(
    "GraphQL: Resource not accessible by personal access token"
  ))]
  Restricted,
  #[snafu(display("you are not logged in"))]
  Unauthenticated,
  #[snafu(display("unknown command `gh {command}`"))]
  UnknownCommand { command: String },
}

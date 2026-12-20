use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub))]
pub enum Error {
  #[snafu(display("failed to set `{option}` to `{value}`"))]
  Configure {
    backtrace: Option<Backtrace>,
    option: String,
    source: BoxError,
    value: String,
  },
  #[snafu(display("failed to generate text with `{harness}`"))]
  Generate {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    source: BoxError,
  },
  #[snafu(display(
    "`{harness}` did not generate text within {} seconds",
    timeout.as_secs(),
  ))]
  GenerateTimeout {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    timeout: Duration,
  },
  #[snafu(display("failed to open session with `{harness}`"))]
  Open {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    source: BoxError,
  },
  #[snafu(display("failed to read attachment `{attachment}`"))]
  ReadAttachment {
    attachment: Attachment,
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("request `{request}` is not open"))]
  RequestNotOpen {
    backtrace: Option<Backtrace>,
    request: ApprovalId,
  },
  #[snafu(display("failed to respond to request `{request}`"))]
  Respond {
    backtrace: Option<Backtrace>,
    request: ApprovalId,
    source: BoxError,
  },
  #[snafu(display("session closed"))]
  SessionClosed { backtrace: Option<Backtrace> },
  #[snafu(display("failed to sign in to `{harness}` with `{method}`"))]
  SignIn {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    method: String,
    source: BoxError,
  },
  #[snafu(display("`{harness}` signs in from a terminal"))]
  SignInUnsupported {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
  },
  #[snafu(display(
    "`{harness}` did not start within {} seconds",
    timeout.as_secs(),
  ))]
  StartTimeout {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    timeout: Duration,
  },
  #[snafu(display("session cannot steer"))]
  SteerUnsupported { backtrace: Option<Backtrace> },
  #[snafu(display("`{harness}` is not signed in"))]
  Unauthenticated {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
  },
}

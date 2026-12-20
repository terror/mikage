use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum ScopeError {
  #[snafu(display(
    "invalid scope `{scope}`: expected `global` or `project:ID`"
  ))]
  Invalid {
    backtrace: Option<Backtrace>,
    scope: String,
  },
}

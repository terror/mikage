use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum HarnessNameError {
  #[snafu(display("invalid harness name `{name}`"))]
  Invalid { name: String },
}

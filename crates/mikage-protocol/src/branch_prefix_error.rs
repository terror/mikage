use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum BranchPrefixError {
  #[snafu(display("invalid branch prefix `{prefix}`"))]
  Invalid { prefix: String },
}

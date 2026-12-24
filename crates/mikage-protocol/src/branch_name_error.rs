use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum BranchNameError {
  #[snafu(display("`{name}` is not a valid branch name"))]
  Invalid { name: String },
}

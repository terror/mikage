use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Verdict {
  Keep { reason: String },
  Remove { branch: Option<String>, keep: Keep },
  Skip,
}

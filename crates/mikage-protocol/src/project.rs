use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Project {
  pub name: String,
  pub root: Utf8PathBuf,
}

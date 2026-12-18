use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct OpenSession {
  pub cwd: Utf8PathBuf,
  pub harness: Harness,
  pub log: Utf8PathBuf,
  pub resume: Option<String>,
}

use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Project {
  pub name: String,
  pub root: Utf8PathBuf,
}

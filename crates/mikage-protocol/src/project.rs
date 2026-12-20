use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Project {
  pub name: String,
  pub root: Utf8PathBuf,
  pub scratch: bool,
}

impl Project {
  pub const SCRATCH: &str = "No project";
}

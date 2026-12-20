use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HarnessInfo {
  pub args: Vec<String>,
  pub base: Option<HarnessName>,
  pub builtin: bool,
  pub enabled: bool,
  pub env: BTreeMap<String, String>,
  pub label: String,
  pub name: HarnessName,
  pub program: String,
  pub secrets: BTreeSet<String>,
}

impl HarnessInfo {
  #[must_use]
  pub fn local(name: HarnessName) -> Self {
    Self {
      args: Vec::new(),
      base: None,
      builtin: false,
      enabled: true,
      env: BTreeMap::new(),
      label: name.to_string(),
      name,
      program: String::new(),
      secrets: BTreeSet::new(),
    }
  }
}

use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Harness {
  pub args: Vec<String>,
  pub driver: DriverKind,
  pub enabled: bool,
  pub env: BTreeMap<String, String>,
  pub exposure: Exposure,
  pub instructions: Instructions,
  pub label: String,
  pub name: HarnessName,
  pub program: String,
  pub versions: Versions,
}

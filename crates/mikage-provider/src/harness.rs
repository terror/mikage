use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Harness {
  pub args: Vec<String>,
  pub driver: DriverKind,
  pub env: BTreeMap<String, String>,
  pub name: HarnessName,
  pub program: String,
}

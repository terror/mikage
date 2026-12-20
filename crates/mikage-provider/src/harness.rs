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
  pub text: Option<TextCommand>,
  pub versions: Versions,
}

impl Harness {
  pub fn argv(&self) -> impl Iterator<Item = &str> {
    std::iter::once(self.program.as_str())
      .chain(self.args.iter().map(String::as_str))
  }
}

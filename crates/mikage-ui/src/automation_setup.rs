use super::*;

#[derive(Serialize)]
pub(crate) struct AutomationSetup<'a> {
  pub(crate) harness: &'a HarnessName,
  pub(crate) options: &'a BTreeMap<String, String>,
  pub(crate) request: &'a str,
}

impl Template for AutomationSetup<'_> {
  const NAME: &'static str = "automation-setup.txt";
}

use super::*;

#[derive(Serialize)]
pub(crate) struct AutomationInstructions;

impl Template for AutomationInstructions {
  const NAME: &'static str = "automation-instructions.txt";
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepGroup {
  pub actions: Vec<String>,
  pub note: Option<String>,
}

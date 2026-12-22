#[derive(Debug, PartialEq)]
pub(crate) struct Branches {
  pub(crate) current: Option<String>,
  pub(crate) names: Vec<String>,
}

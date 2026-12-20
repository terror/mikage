use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Generation {
  pub model: Option<String>,
  pub prompt: String,
  pub timeout: Duration,
}

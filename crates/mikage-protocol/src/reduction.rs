use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Reduction {
  pub after: u64,
  pub before: u64,
}

use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
  pub attempts: u32,
  pub effect: String,
  pub id: EffectId,
}

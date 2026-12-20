use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Settle {
  Done { id: EffectId },
  Failed { error: String, id: EffectId },
}

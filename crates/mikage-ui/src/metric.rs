use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Metric {
  Cost,
  Tokens,
}

impl Metric {
  pub(crate) const ALL: [Self; 2] = [Self::Cost, Self::Tokens];

  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Cost => "cost",
      Self::Tokens => "tokens",
    }
  }

  pub(crate) fn keys(self) -> &'static [&'static str] {
    match self {
      Self::Cost => &["c"],
      Self::Tokens => &["t"],
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Cost => "Cost",
      Self::Tokens => "Tokens",
    }
  }

  pub(crate) fn value(self, total: &UsageTotal) -> f64 {
    match self {
      Self::Cost => total.cost.values().sum(),
      #[expect(clippy::cast_precision_loss)]
      Self::Tokens => total.tokens.total() as f64,
    }
  }
}

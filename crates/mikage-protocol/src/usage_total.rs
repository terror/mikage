use super::*;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct UsageTotal {
  pub cost: BTreeMap<String, f64>,
  pub tokens: Tokens,
  pub unpriced: u64,
}

impl UsageTotal {
  pub fn add(&mut self, usage: &Usage) {
    self.tokens += usage.tokens;

    match &usage.cost {
      Some(cost) => {
        *self.cost.entry(cost.currency.clone()).or_default() += cost.amount;
      }
      None => self.unpriced += usage.tokens.total(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn add() {
    let usage = |n: u64, cost: Option<(f64, &str)>| Usage {
      context: None,
      cost: cost.map(|(amount, currency)| Cost {
        amount,
        currency: currency.into(),
      }),
      model: None,
      tokens: Tokens {
        cache_read: n,
        cache_write: n * 2,
        input: n * 3,
        output: n * 4,
        reasoning: n * 5,
      },
    };

    let mut total = UsageTotal::default();

    for usage in [
      usage(2, Some((0.5, "USD"))),
      usage(3, Some((0.25, "USD"))),
      usage(5, Some((1.0, "EUR"))),
      usage(7, None),
    ] {
      total.add(&usage);
    }

    assert_eq!(
      total,
      UsageTotal {
        cost: [("EUR".into(), 1.0), ("USD".into(), 0.75)].into(),
        tokens: Tokens {
          cache_read: 17,
          cache_write: 34,
          input: 51,
          output: 68,
          reasoning: 85,
        },
        unpriced: 70,
      },
    );
  }
}

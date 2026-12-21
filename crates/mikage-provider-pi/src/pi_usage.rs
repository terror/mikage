use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PiUsage {
  #[serde(default)]
  pub(crate) cache_read: u64,
  #[serde(default)]
  pub(crate) cache_write: u64,
  pub(crate) cost: Option<PiCost>,
  pub(crate) input: u64,
  pub(crate) output: u64,
  #[serde(default)]
  pub(crate) reasoning: u64,
}

impl PiUsage {
  pub(crate) fn usage(self, model: Option<String>) -> Usage {
    Usage {
      context: None,
      cost: self
        .cost
        .map(|cost| cost.total)
        .filter(|total| *total > 0.0)
        .map(|amount| Cost {
          amount,
          currency: "USD".into(),
        }),
      model,
      tokens: Tokens {
        cache_read: self.cache_read,
        cache_write: self.cache_write,
        input: self.input,
        output: self.output,
        reasoning: self.reasoning,
      },
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, serde_json::json};

  #[test]
  fn usage() {
    #[track_caller]
    fn case(total: f64, expected: Option<&Cost>) {
      assert_eq!(
        serde_json::from_value::<PiUsage>(json!({
          "input": 1,
          "output": 2,
          "cost": {"total": total},
        }))
        .unwrap()
        .usage(None)
        .cost
        .as_ref(),
        expected,
      );
    }

    case(0.0, None);

    case(
      0.5,
      Some(&Cost {
        amount: 0.5,
        currency: "USD".into(),
      }),
    );
  }
}

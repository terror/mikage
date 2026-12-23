use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Answer {
  #[serde(default, rename = "_meta")]
  pub meta: Option<Value>,
  #[serde(deserialize_with = "Answer::stop_reason")]
  pub stop_reason: StopReason,
  #[serde(default)]
  pub usage: Option<Value>,
}

impl Answer {
  pub(crate) fn model(&self) -> Option<String> {
    self
      .meta
      .as_ref()?
      .pointer("/quota/model_usage")?
      .as_array()?
      .iter()
      .filter_map(|entry| {
        Some((
          entry.pointer("/token_count/totalTokens")?.as_u64()?,
          entry.get("model")?.as_str()?,
        ))
      })
      .max_by_key(|(total, _)| *total)
      .map(|(_, model)| model.into())
  }

  fn stop_reason<'de, D: Deserializer<'de>>(
    deserializer: D,
  ) -> Result<StopReason, D::Error> {
    Ok(
      v1::StopReason::deserialize(Value::deserialize(deserializer)?)
        .map_or(StopReason::Other, Normalize::normalize),
    )
  }

  pub(crate) fn tokens(&self) -> Option<Tokens> {
    let usage = self.usage.as_ref()?;

    let count =
      |key: &str| usage.get(key).and_then(Value::as_u64).unwrap_or_default();

    let total = usage.get("totalTokens")?.as_u64()?;

    let cache_read = count("cachedReadTokens");

    let cache_write = count("cachedWriteTokens");

    let output = count("outputTokens");

    Some(Tokens {
      cache_read,
      cache_write,
      input: total.saturating_sub(output + cache_read + cache_write),
      output,
      reasoning: count("thoughtTokens"),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn stop_reason() {
    #[track_caller]
    fn case(reason: &str, expected: StopReason) {
      assert_eq!(
        serde_json::from_value::<Answer>(json!({"stopReason": reason}))
          .unwrap()
          .stop_reason,
        expected,
      );
    }

    case("max_tokens", StopReason::MaxTokens);
    case("foo", StopReason::Other);
  }

  #[test]
  fn usage() {
    #[track_caller]
    fn case(json: Value, model: Option<&str>, tokens: Option<Tokens>) {
      let answer = serde_json::from_value::<Answer>(json).unwrap();

      assert_eq!(answer.model().as_deref(), model);

      assert_eq!(answer.tokens(), tokens);
    }

    case(json!({"stopReason": "end_turn"}), None, None);

    case(
      json!({
        "stopReason": "end_turn",
        "usage": {
          "inputTokens": 2,
          "outputTokens": 4,
          "cachedReadTokens": 8,
          "cachedWriteTokens": 16,
          "thoughtTokens": 1,
          "totalTokens": 30,
        },
        "_meta": {
          "quota": {
            "model_usage": [
              {"model": "foo", "token_count": {"totalTokens": 1}},
              {"model": "bar", "token_count": {"totalTokens": 30}},
              {"model": "baz"},
            ],
          },
        },
      }),
      Some("bar"),
      Some(Tokens {
        cache_read: 8,
        cache_write: 16,
        input: 2,
        output: 4,
        reasoning: 1,
      }),
    );

    case(
      json!({
        "stopReason": "end_turn",
        "usage": {"inputTokens": 24, "outputTokens": 4, "cachedReadTokens": 8, "totalTokens": 28},
      }),
      None,
      Some(Tokens {
        cache_read: 8,
        cache_write: 0,
        input: 16,
        output: 4,
        reasoning: 0,
      }),
    );
  }
}

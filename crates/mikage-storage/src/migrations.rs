use super::*;

pub(crate) const MIGRATIONS: &[Migration] = &[
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Additive,
  Migration::Events(redact),
];

fn redact(event: &mut Value) {
  if event["type"] == "clone-started"
    && let Some(url) = event["url"].as_str().and_then(CloneUrl::redacted)
  {
    event["url"] = url.into();
  }
}

#[cfg(test)]
mod tests {
  use {super::*, serde_json::json};

  #[test]
  fn redact() {
    #[track_caller]
    fn case(mut event: Value, expected: &Value) {
      super::redact(&mut event);

      assert_eq!(event, *expected);
    }

    case(
      json!({"type": "clone-started", "url": "https://foo:bar@baz/qux"}),
      &json!({"type": "clone-started", "url": "https://baz/qux"}),
    );

    case(
      json!({"type": "clone-started", "url": "https://foo@bar/baz"}),
      &json!({"type": "clone-started", "url": "https://bar/baz"}),
    );

    let other = json!({"type": "foo", "url": "https://foo:bar@baz/qux"});

    case(other.clone(), &other);
  }
}

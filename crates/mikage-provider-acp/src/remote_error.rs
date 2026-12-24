use super::*;

#[derive(Debug)]
pub struct RemoteError {
  pub(crate) code: v1::ErrorCode,
  message: String,
  resets: Option<Timestamp>,
}

impl RemoteError {
  const LEN: usize = 8000;

  fn details(data: &Value) -> Option<&str> {
    data
      .as_str()
      .or_else(|| data.get("details")?.as_str())
      .map(str::trim)
      .filter(|details| !details.is_empty())
  }

  pub(crate) fn limited(&self) -> Option<TurnOutcome> {
    (self.code == v1::ErrorCode::QuotaExceeded).then(|| TurnOutcome::Limited {
      message: self.message.clone(),
      resets: self.resets,
    })
  }
}

impl Display for RemoteError {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.message)
  }
}

impl From<v1::Error> for RemoteError {
  fn from(error: v1::Error) -> Self {
    let v1::Error {
      code,
      data,
      message,
      ..
    } = error;

    let message = if message.is_empty() {
      i32::from(code).to_string()
    } else {
      message
    };

    let message = match data.as_ref().and_then(Self::details) {
      Some(details) => format!("{message}: {details}"),
      None => message,
    };

    Self {
      code,
      message: message.chars().take(Self::LEN).collect(),
      resets: data
        .and_then(|data| v1::QuotaExceededErrorData::deserialize(data).ok())
        .and_then(|data| data.resets_at)
        .and_then(|resets| resets.parse::<Timestamp>().ok()),
    }
  }
}

impl std::error::Error for RemoteError {}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn message() {
    #[track_caller]
    fn case(message: &str, data: Value, expected: &str) {
      assert_eq!(
        RemoteError::from(v1::Error::new(-32602, message).data(data))
          .to_string(),
        expected,
      );
    }

    case("foo", json!("bar"), "foo: bar");
    case(
      "foo",
      json!({"details": " bar\n", "token": "baz"}),
      "foo: bar",
    );
    case("foo", json!({"details": {"token": "bar"}}), "foo");
    case("foo", json!([{"token": "bar"}]), "foo");
    case("", json!(null), "-32602");
    case(
      "foo",
      json!("é".repeat(RemoteError::LEN)),
      &format!("foo: {}", "é".repeat(RemoteError::LEN - 5)),
    );
  }
}

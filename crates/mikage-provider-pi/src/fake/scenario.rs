use super::*;

#[derive(Clone, Copy)]
pub(crate) enum Scenario {
  Ask,
  Compact,
  Echo,
  Error,
  Exhaust,
  Late,
  Length,
  Model,
  Reply,
  Retry,
  Tool,
  Usage,
  Wait,
  Wake,
}

impl FromStr for Scenario {
  type Err = Error;

  fn from_str(prompt: &str) -> Result<Self> {
    Ok(match prompt {
      "ask" => Self::Ask,
      "bar" | "baz" | "foo" => Self::Reply,
      "compact" => Self::Compact,
      "echo" => Self::Echo,
      "error" => Self::Error,
      "exhaust" => Self::Exhaust,
      "late" => Self::Late,
      "length" => Self::Length,
      "model" => Self::Model,
      "retry" => Self::Retry,
      "tool" => Self::Tool,
      "usage" => Self::Usage,
      "wait" => Self::Wait,
      "wake" => Self::Wake,
      _ => return error::UnknownScenario { prompt }.fail(),
    })
  }
}

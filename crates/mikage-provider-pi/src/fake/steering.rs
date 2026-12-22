use super::*;

pub(crate) enum Steering {
  Ask,
  Hold,
  Reply,
  Wait,
}

impl FromStr for Steering {
  type Err = Error;

  fn from_str(prompt: &str) -> Result<Self> {
    Ok(match prompt {
      "ask" => Self::Ask,
      "bar" | "baz" | "foo" => Self::Reply,
      "hold" => Self::Hold,
      "wait" => Self::Wait,
      _ => return error::UnknownScenario { prompt }.fail(),
    })
  }
}

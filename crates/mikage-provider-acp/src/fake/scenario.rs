use super::*;

pub(crate) enum Scenario {
  Ask(Option<String>),
  Commands,
  Compact,
  Config,
  Crash,
  Echo,
  Exhaust,
  Expire,
  Fail,
  Flood(usize),
  Hang(Utf8PathBuf),
  Hold(OnCancel),
  Limit(Option<String>),
  Link,
  Mcp(String),
  Mode(String),
  Option,
  Quota,
  Reconnect,
  Reply,
  Retry,
  Servers,
  Steps,
  Tool,
  Usage(Option<f64>),
  Wake(Wake),
}

impl FromStr for Scenario {
  type Err = Error;

  fn from_str(prompt: &str) -> Result<Self> {
    let (word, argument) = prompt
      .split_once(' ')
      .map_or((prompt, None), |(word, argument)| (word, Some(argument)));

    let scenario = match (word, argument) {
      ("<task_result", _)
      | ("Continue", Some("where you left off."))
      | ("bar" | "baz" | "foo", None) => Some(Self::Reply),
      ("ask", text) => Some(Self::Ask(text.map(Into::into))),
      ("commands", None) => Some(Self::Commands),
      ("compact", None) => Some(Self::Compact),
      ("config", None) => Some(Self::Config),
      ("crash", None) => Some(Self::Crash),
      ("echo", None) => Some(Self::Echo),
      ("exhaust", None) => Some(Self::Exhaust),
      ("expire", None) => Some(Self::Expire),
      ("fail", None) => Some(Self::Fail),
      ("fault", None) => Some(Self::Hold(OnCancel::Fail)),
      ("flood", Some(count)) => count.parse().ok().map(Self::Flood),
      ("hang", Some(path)) => Some(Self::Hang(path.into())),
      ("late", None) => Some(Self::Hold(OnCancel::Ask)),
      ("limit", resets) => Some(Self::Limit(resets.map(Into::into))),
      ("link", _) => Some(Self::Link),
      ("mcp", Some(tool)) => Some(Self::Mcp(tool.into())),
      ("mode", Some(mode)) => Some(Self::Mode(mode.into())),
      ("option", None) => Some(Self::Option),
      ("quota", None) => Some(Self::Quota),
      ("reconnect", None) => Some(Self::Reconnect),
      ("retry", None) => Some(Self::Retry),
      ("servers", None) => Some(Self::Servers),
      ("steps", None) => Some(Self::Steps),
      ("stuck", None) => Some(Self::Hold(OnCancel::Ignore)),
      ("tool", None) => Some(Self::Tool),
      ("usage", None) => Some(Self::Usage(None)),
      ("usage", Some(cost)) => cost.parse().ok().map(Some).map(Self::Usage),
      ("wait", None) => Some(Self::Hold(OnCancel::Finish)),
      ("wake", None | Some("once")) => Some(Self::Wake(Wake::Once)),
      ("wake", Some("hold")) => Some(Self::Wake(Wake::Hold)),
      ("wake", Some("stuck")) => Some(Self::Wake(Wake::Stuck)),
      _ => None,
    };

    scenario.context(error::UnknownScenario { prompt })
  }
}

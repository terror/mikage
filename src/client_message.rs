use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(DefaultGenerator))]
pub enum ClientMessage {
  Hello { version: u32 },
  Unwatch { pane: PaneId },
  Watch { have: Option<u64>, pane: PaneId },
}

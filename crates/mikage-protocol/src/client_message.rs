use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(DefaultGenerator))]
pub enum ClientMessage {
  Input { data: Vec<u8>, pane: PaneId },
  Unwatch { pane: PaneId },
  Watch { have: Option<u64>, pane: PaneId },
}

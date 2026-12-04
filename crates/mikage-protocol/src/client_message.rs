use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(DefaultGenerator))]
pub enum ClientMessage {
  Claim { size: Size, window: WindowId },
  Input { data: Vec<u8>, pane: PaneId },
  Release { window: WindowId },
  Unwatch { pane: PaneId },
  Watch { have: Option<u64>, pane: PaneId },
}

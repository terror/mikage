use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(DefaultGenerator))]
pub enum ServerMessage {
  Closed {
    pane: PaneId,
  },
  Hello {
    instance: u64,
    version: u32,
  },
  Output {
    data: Vec<u8>,
    offset: u64,
    pane: PaneId,
  },
  Snapshot {
    data: Vec<u8>,
    offset: u64,
    pane: PaneId,
    size: Size,
  },
}

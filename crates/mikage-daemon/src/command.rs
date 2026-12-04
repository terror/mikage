use super::*;

pub(crate) enum Command {
  Claim {
    connection: u64,
    size: Option<Size>,
    window: WindowId,
  },
  Disconnect {
    connection: u64,
  },
  Input {
    data: Vec<u8>,
    pane: PaneId,
  },
}

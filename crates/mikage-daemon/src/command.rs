use super::*;

pub(crate) enum Command {
  Claim(Claim),
  Disconnect {
    connection: ConnectionId,
  },
  Input {
    data: Vec<u8>,
    pane: PaneId,
  },
  Release {
    connection: ConnectionId,
    window: WindowId,
  },
}

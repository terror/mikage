use super::*;

pub(crate) enum Request {
  Resize {
    size: Option<Size>,
    window: WindowId,
  },
  Snapshot {
    pane: PaneId,
  },
}

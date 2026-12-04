#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Cursor {
  Streaming(u64),
  Waiting(u64),
}

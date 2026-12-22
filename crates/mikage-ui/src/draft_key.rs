use super::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum DraftKey {
  Automation,
  Hero,
  Thread(ThreadId),
}

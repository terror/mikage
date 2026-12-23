use super::*;

#[derive(Debug)]
pub(crate) struct Rename {
  pub(crate) back: Option<(String, bool)>,
  pub(crate) place: Place,
  pub(crate) thread: ThreadId,
  pub(crate) title: TextEdit,
}

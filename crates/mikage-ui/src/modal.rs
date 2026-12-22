use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Modal {
  Settings(Pane),
  Usage(UsageView),
  Viewer(Viewer),
}

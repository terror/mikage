use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Call<'a> {
  pub(crate) detail: &'a ToolDetail,
  pub(crate) index: usize,
  pub(crate) kind: WorkKind,
  pub(crate) live: bool,
  pub(crate) status: ToolCallStatus,
  pub(crate) title: &'a str,
}

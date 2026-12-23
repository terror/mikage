use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ToastAction {
  Allow {
    approval: ApprovalId,
    option: String,
  },
  Open(ThreadId),
}

impl ToastAction {
  pub(crate) fn label(&self) -> &'static str {
    match self {
      Self::Allow { .. } => "Allow once",
      Self::Open(_) => "Open",
    }
  }

  pub(crate) fn name(&self) -> &'static str {
    match self {
      Self::Allow { .. } => "allow",
      Self::Open(_) => "open",
    }
  }

  pub(crate) fn perform(&self, s: &mut State) {
    match self {
      Self::Allow { approval, option } => s.resolve(
        *approval,
        ApprovalResponse::Selected {
          option: option.clone(),
        },
      ),
      Self::Open(thread) => s.select(Selection::Thread(*thread)),
    }
  }
}

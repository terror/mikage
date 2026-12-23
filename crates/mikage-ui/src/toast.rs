use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Toast {
  pub(crate) actions: Vec<ToastAction>,
  pub(crate) key: String,
  pub(crate) lifetime: Lifetime,
  pub(crate) line: Option<String>,
  pub(crate) status: Status,
  pub(crate) title: String,
}

impl Toast {
  pub(crate) fn stands(&self, s: &State) -> bool {
    if let Lifetime::Until(approval) = self.lifetime
      && !s.model.pending_approvals().any(|(id, _)| id == approval)
    {
      return false;
    }

    self.thread().is_none_or(|thread| {
      s.model.threads().contains_key(&thread) && !s.watches(thread)
    })
  }

  pub(crate) fn thread(&self) -> Option<ThreadId> {
    self.actions.iter().find_map(|action| match action {
      ToastAction::Allow { .. } => None,
      ToastAction::Open(thread) => Some(*thread),
    })
  }
}

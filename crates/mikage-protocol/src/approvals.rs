use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Approvals {
  approvals: BTreeMap<ApprovalId, Approval>,
  pending: BTreeSet<ApprovalId>,
}

impl Approvals {
  pub(crate) fn all(&self) -> &BTreeMap<ApprovalId, Approval> {
    &self.approvals
  }

  pub(crate) fn expire(
    &mut self,
    reason: &str,
    ended: impl Fn(&Approval) -> bool,
  ) {
    let ended = self
      .pending()
      .filter(|(_, approval)| ended(approval))
      .map(|(id, _)| id)
      .collect::<Vec<ApprovalId>>();

    for id in ended {
      self.settle(
        id,
        ApprovalState::Expired {
          reason: reason.into(),
        },
      );
    }
  }

  pub(crate) fn insert(&mut self, id: ApprovalId, approval: Approval) {
    if approval.state == ApprovalState::Pending {
      self.pending.insert(id);
    }

    self.approvals.insert(id, approval);
  }

  pub(crate) fn pending(
    &self,
  ) -> impl Iterator<Item = (ApprovalId, &Approval)> {
    self.pending.iter().map(|id| (*id, &self.approvals[id]))
  }

  pub(crate) fn retain(&mut self, keep: impl Fn(&Approval) -> bool) {
    self.approvals.retain(|_, approval| keep(approval));

    let approvals = &self.approvals;

    self.pending.retain(|id| approvals.contains_key(id));
  }

  pub(crate) fn settle(&mut self, id: ApprovalId, state: ApprovalState) {
    if let Some(approval) = self.approvals.get_mut(&id) {
      approval.state = state;
      self.pending.remove(&id);
    }
  }
}

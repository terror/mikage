use super::*;

impl State {
  pub(super) fn approval_expired(
    &mut self,
    id: ApprovalId,
    reason: &str,
  ) -> Result<(), StateError> {
    self.pending_approval(id)?.state = ApprovalState::Expired {
      reason: reason.into(),
    };

    Ok(())
  }

  pub(super) fn approval_requested(
    &mut self,
    detail: &ToolDetail,
    id: ApprovalId,
    input: bool,
    options: &[ApprovalOption],
    session: SessionId,
    title: &str,
  ) -> Result<(), StateError> {
    ensure! {
      !self.approvals.contains_key(&id),
      state_error::ApprovalExists { id },
    }

    let thread = self.running_session(session)?.thread;

    self.thread(thread)?.snoozed = None;

    let (run, index) =
      self.session_run(session).map_or((None, 0), |(id, run)| {
        (Some(id), run.transcript.items().len())
      });

    self.approvals.insert(
      id,
      Approval {
        detail: detail.clone(),
        index,
        input,
        options: options.to_vec(),
        run,
        session,
        state: ApprovalState::Pending,
        title: title.into(),
      },
    );

    Ok(())
  }

  pub(super) fn approval_resolved(
    &mut self,
    id: ApprovalId,
    response: &ApprovalResponse,
  ) -> Result<(), StateError> {
    let approval = self.pending_approval(id)?;

    match response {
      ApprovalResponse::Answered { .. } => ensure! {
        approval.input,
        state_error::ApprovalInput { id },
      },
      ApprovalResponse::Declined => {}
      ApprovalResponse::Selected { option } => ensure! {
        approval.options.iter().any(|candidate| candidate.id == *option),
        state_error::ApprovalOptionNotFound { id, option },
      },
    }

    approval.state = ApprovalState::Resolved {
      response: response.clone(),
    };

    Ok(())
  }
}

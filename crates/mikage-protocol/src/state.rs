use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
  approvals: BTreeMap<ApprovalId, Approval>,
  sessions: BTreeMap<SessionId, Session>,
  threads: BTreeMap<ThreadId, Thread>,
}

impl State {
  pub fn apply(&mut self, event: &Event) -> Result<(), StateError> {
    match event {
      Event::ApprovalRequested {
        id,
        options,
        session,
        title,
      } => {
        ensure! {
          !self.approvals.contains_key(id),
          state_error::ApprovalExists { id: *id },
        }

        self.running_session(*session)?;

        self.approvals.insert(
          *id,
          Approval {
            options: options.clone(),
            response: None,
            session: *session,
            title: title.clone(),
          },
        );
      }
      Event::ApprovalResolved { id, response } => {
        let approval = self
          .approvals
          .get_mut(id)
          .context(state_error::ApprovalNotFound { id: *id })?;

        ensure! {
          approval.response.is_none(),
          state_error::ApprovalResolved { id: *id },
        }

        if let ApprovalResponse::Selected { option } = response {
          ensure! {
            approval.options.iter().any(|candidate| candidate.id == *option),
            state_error::ApprovalOptionNotFound { id: *id, option },
          }
        }

        approval.response = Some(response.clone());
      }
      Event::SessionEnded { id } => {
        self.running_session(*id)?.state = SessionState::Ended;
      }
      Event::SessionStarted {
        harness,
        id,
        thread,
      } => {
        ensure! {
          !self.sessions.contains_key(id),
          state_error::SessionExists { id: *id },
        }

        self.open_thread(*thread)?;

        self.sessions.insert(
          *id,
          Session {
            harness: harness.clone(),
            state: SessionState::Running,
            thread: *thread,
          },
        );
      }
      Event::ThreadClosed { id } => {
        ensure! {
          !self.sessions.values().any(|session| {
            session.thread == *id && session.state == SessionState::Running
          }),
          state_error::ThreadSessionsRunning { id: *id },
        }

        self.open_thread(*id)?.state = ThreadState::Closed;
      }
      Event::ThreadCreated {
        id,
        repository,
        title,
        worktree,
      } => {
        ensure! {
          !self.threads.contains_key(id),
          state_error::ThreadExists { id: *id },
        }

        self.threads.insert(
          *id,
          Thread {
            repository: repository.clone(),
            state: ThreadState::Open,
            title: title.clone(),
            worktree: worktree.clone(),
          },
        );
      }
    }

    Ok(())
  }

  pub fn approvals(&self) -> &BTreeMap<ApprovalId, Approval> {
    &self.approvals
  }

  fn open_thread(&mut self, id: ThreadId) -> Result<&mut Thread, StateError> {
    let thread = self
      .threads
      .get_mut(&id)
      .context(state_error::ThreadNotFound { id })?;

    ensure! {
      thread.state == ThreadState::Open,
      state_error::ThreadClosed { id },
    }

    Ok(thread)
  }

  pub fn pending_approvals(
    &self,
  ) -> impl Iterator<Item = (&ApprovalId, &Approval)> {
    self
      .approvals
      .iter()
      .filter(|(_, approval)| approval.response.is_none())
  }

  fn running_session(
    &mut self,
    id: SessionId,
  ) -> Result<&mut Session, StateError> {
    let session = self
      .sessions
      .get_mut(&id)
      .context(state_error::SessionNotFound { id })?;

    ensure! {
      session.state == SessionState::Running,
      state_error::SessionEnded { id },
    }

    Ok(session)
  }

  pub fn sessions(&self) -> &BTreeMap<SessionId, Session> {
    &self.sessions
  }

  pub fn threads(&self) -> &BTreeMap<ThreadId, Thread> {
    &self.threads
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  struct Ids {
    approval: ApprovalId,
    session: SessionId,
    thread: ThreadId,
  }

  impl Ids {
    fn approval_requested(&self) -> Event {
      Event::ApprovalRequested {
        id: self.approval,
        options: vec![Self::option()],
        session: self.session,
        title: "baz".into(),
      }
    }

    fn approval_resolved(&self) -> Event {
      self.approval_selected("qux")
    }

    fn approval_selected(&self, option: &str) -> Event {
      Event::ApprovalResolved {
        id: self.approval,
        response: ApprovalResponse::Selected {
          option: option.into(),
        },
      }
    }

    fn new() -> Self {
      Self {
        approval: ApprovalId::generate(),
        session: SessionId::generate(),
        thread: ThreadId::generate(),
      }
    }

    fn option() -> ApprovalOption {
      ApprovalOption {
        id: "qux".into(),
        kind: ApprovalOptionKind::AllowOnce,
        name: "quux".into(),
      }
    }

    fn session_ended(&self) -> Event {
      Event::SessionEnded { id: self.session }
    }

    fn session_started(&self) -> Event {
      Event::SessionStarted {
        harness: "bar".parse().unwrap(),
        id: self.session,
        thread: self.thread,
      }
    }

    fn thread_closed(&self) -> Event {
      Event::ThreadClosed { id: self.thread }
    }

    fn thread_created(&self) -> Event {
      Event::ThreadCreated {
        id: self.thread,
        repository: "/foo".into(),
        title: "bar".into(),
        worktree: "/baz".into(),
      }
    }
  }

  #[test]
  fn apply() {
    let ids = Ids::new();

    let mut state = State::default();

    for event in [
      ids.thread_created(),
      ids.session_started(),
      ids.approval_requested(),
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state
        .pending_approvals()
        .map(|(id, _)| *id)
        .collect::<Vec<_>>(),
      [ids.approval],
    );

    for event in [
      ids.approval_resolved(),
      ids.session_ended(),
      ids.thread_closed(),
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(state.pending_approvals().count(), 0);

    assert_eq!(
      state,
      State {
        approvals: [(
          ids.approval,
          Approval {
            options: vec![Ids::option()],
            response: Some(ApprovalResponse::Selected {
              option: "qux".into(),
            }),
            session: ids.session,
            title: "baz".into(),
          },
        )]
        .into(),
        sessions: [(
          ids.session,
          Session {
            harness: "bar".parse().unwrap(),
            state: SessionState::Ended,
            thread: ids.thread,
          },
        )]
        .into(),
        threads: [(
          ids.thread,
          Thread {
            repository: "/foo".into(),
            state: ThreadState::Closed,
            title: "bar".into(),
            worktree: "/baz".into(),
          },
        )]
        .into(),
      },
    );
  }

  #[test]
  fn errors() {
    #[track_caller]
    fn case(events: &[Event], expected: &str) {
      let mut state = State::default();

      let (last, rest) = events.split_last().unwrap();

      for event in rest {
        state.apply(event).unwrap();
      }

      let before = state.clone();

      assert_eq!(state.apply(last).unwrap_err().to_string(), expected);

      assert_eq!(state, before);
    }

    let ids = Ids::new();

    let Ids {
      approval,
      session,
      thread,
    } = ids;

    case(
      &[
        ids.thread_created(),
        ids.session_started(),
        ids.approval_requested(),
        ids.approval_requested(),
      ],
      &format!("approval `{approval}` already exists"),
    );

    case(
      &[ids.approval_resolved()],
      &format!("approval `{approval}` not found"),
    );

    case(
      &[
        ids.thread_created(),
        ids.session_started(),
        ids.approval_requested(),
        ids.approval_selected("foo"),
      ],
      &format!("approval `{approval}` has no option `foo`"),
    );

    case(
      &[
        ids.thread_created(),
        ids.session_started(),
        ids.approval_requested(),
        ids.approval_resolved(),
        ids.approval_resolved(),
      ],
      &format!("approval `{approval}` already resolved"),
    );

    case(
      &[ids.approval_requested()],
      &format!("session `{session}` not found"),
    );

    case(
      &[
        ids.thread_created(),
        ids.session_started(),
        ids.session_ended(),
        ids.approval_requested(),
      ],
      &format!("session `{session}` already ended"),
    );

    case(
      &[ids.session_ended()],
      &format!("session `{session}` not found"),
    );

    case(
      &[
        ids.thread_created(),
        ids.session_started(),
        ids.session_ended(),
        ids.session_ended(),
      ],
      &format!("session `{session}` already ended"),
    );

    case(
      &[
        ids.thread_created(),
        ids.session_started(),
        ids.session_started(),
      ],
      &format!("session `{session}` already exists"),
    );

    case(
      &[ids.session_started()],
      &format!("thread `{thread}` not found"),
    );

    case(
      &[
        ids.thread_created(),
        ids.thread_closed(),
        ids.session_started(),
      ],
      &format!("thread `{thread}` is closed"),
    );

    case(
      &[
        ids.thread_created(),
        ids.thread_closed(),
        ids.thread_closed(),
      ],
      &format!("thread `{thread}` is closed"),
    );

    case(
      &[
        ids.thread_created(),
        ids.session_started(),
        ids.thread_closed(),
      ],
      &format!("thread `{thread}` has running sessions"),
    );

    case(
      &[ids.thread_created(), ids.thread_created()],
      &format!("thread `{thread}` already exists"),
    );
  }
}

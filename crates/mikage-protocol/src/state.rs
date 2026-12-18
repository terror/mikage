use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
  approvals: BTreeMap<ApprovalId, Approval>,
  sessions: BTreeMap<SessionId, Session>,
  tasks: BTreeMap<TaskId, Task>,
}

impl State {
  pub fn apply(&mut self, event: &Event) -> Result<(), StateError> {
    match event {
      Event::ApprovalRequested { id, session, title } => {
        ensure! {
          !self.approvals.contains_key(id),
          state_error::ApprovalExists { id: *id },
        }

        self.running_session(*session)?;

        self.approvals.insert(
          *id,
          Approval {
            decision: None,
            session: *session,
            title: title.clone(),
          },
        );
      }
      Event::ApprovalResolved { decision, id } => {
        let approval = self
          .approvals
          .get_mut(id)
          .context(state_error::ApprovalNotFound { id: *id })?;

        ensure! {
          approval.decision.is_none(),
          state_error::ApprovalResolved { id: *id },
        }

        approval.decision = Some(*decision);
      }
      Event::SessionEnded { id } => {
        self.running_session(*id)?.state = SessionState::Ended;
      }
      Event::SessionStarted { harness, id, task } => {
        ensure! {
          !self.sessions.contains_key(id),
          state_error::SessionExists { id: *id },
        }

        self.open_task(*task)?;

        self.sessions.insert(
          *id,
          Session {
            harness: harness.clone(),
            state: SessionState::Running,
            task: *task,
          },
        );
      }
      Event::TaskClosed { id } => {
        ensure! {
          !self.sessions.values().any(|session| {
            session.task == *id && session.state == SessionState::Running
          }),
          state_error::TaskSessionsRunning { id: *id },
        }

        self.open_task(*id)?.state = TaskState::Closed;
      }
      Event::TaskCreated {
        id,
        repository,
        title,
        worktree,
      } => {
        ensure! {
          !self.tasks.contains_key(id),
          state_error::TaskExists { id: *id },
        }

        self.tasks.insert(
          *id,
          Task {
            repository: repository.clone(),
            state: TaskState::Open,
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

  fn open_task(&mut self, id: TaskId) -> Result<&mut Task, StateError> {
    let task = self
      .tasks
      .get_mut(&id)
      .context(state_error::TaskNotFound { id })?;

    ensure! {
      task.state == TaskState::Open,
      state_error::TaskClosed { id },
    }

    Ok(task)
  }

  pub fn pending_approvals(
    &self,
  ) -> impl Iterator<Item = (&ApprovalId, &Approval)> {
    self
      .approvals
      .iter()
      .filter(|(_, approval)| approval.decision.is_none())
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

  pub fn tasks(&self) -> &BTreeMap<TaskId, Task> {
    &self.tasks
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  struct Ids {
    approval: ApprovalId,
    session: SessionId,
    task: TaskId,
  }

  impl Ids {
    fn approval_requested(&self) -> Event {
      Event::ApprovalRequested {
        id: self.approval,
        session: self.session,
        title: "baz".into(),
      }
    }

    fn approval_resolved(&self) -> Event {
      Event::ApprovalResolved {
        decision: Decision::AllowOnce,
        id: self.approval,
      }
    }

    fn new() -> Self {
      Self {
        approval: ApprovalId::generate(),
        session: SessionId::generate(),
        task: TaskId::generate(),
      }
    }

    fn session_ended(&self) -> Event {
      Event::SessionEnded { id: self.session }
    }

    fn session_started(&self) -> Event {
      Event::SessionStarted {
        harness: "bar".parse().unwrap(),
        id: self.session,
        task: self.task,
      }
    }

    fn task_closed(&self) -> Event {
      Event::TaskClosed { id: self.task }
    }

    fn task_created(&self) -> Event {
      Event::TaskCreated {
        id: self.task,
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
      ids.task_created(),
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
      ids.task_closed(),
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
            decision: Some(Decision::AllowOnce),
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
            task: ids.task,
          },
        )]
        .into(),
        tasks: [(
          ids.task,
          Task {
            repository: "/foo".into(),
            state: TaskState::Closed,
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
      task,
    } = ids;

    case(
      &[
        ids.task_created(),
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
        ids.task_created(),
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
        ids.task_created(),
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
        ids.task_created(),
        ids.session_started(),
        ids.session_ended(),
        ids.session_ended(),
      ],
      &format!("session `{session}` already ended"),
    );

    case(
      &[
        ids.task_created(),
        ids.session_started(),
        ids.session_started(),
      ],
      &format!("session `{session}` already exists"),
    );

    case(
      &[ids.session_started()],
      &format!("task `{task}` not found"),
    );

    case(
      &[ids.task_created(), ids.task_closed(), ids.session_started()],
      &format!("task `{task}` is closed"),
    );

    case(
      &[ids.task_created(), ids.task_closed(), ids.task_closed()],
      &format!("task `{task}` is closed"),
    );

    case(
      &[ids.task_created(), ids.session_started(), ids.task_closed()],
      &format!("task `{task}` has running sessions"),
    );

    case(
      &[ids.task_created(), ids.task_created()],
      &format!("task `{task}` already exists"),
    );
  }
}

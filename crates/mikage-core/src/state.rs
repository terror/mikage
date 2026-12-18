use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
  sessions: BTreeMap<SessionId, Session>,
  tasks: BTreeMap<TaskId, Task>,
}

impl State {
  pub fn apply(&mut self, event: &Event) -> Result<(), StateError> {
    match event {
      Event::SessionEnded { id } => {
        let session = self
          .sessions
          .get_mut(id)
          .context(state_error::SessionNotFound { id: *id })?;

        ensure! {
          session.state == SessionState::Running,
          state_error::SessionEnded { id: *id },
        }

        session.state = SessionState::Ended;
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
        self.open_task(*id)?.state = TaskState::Closed;
      }
      Event::TaskCreated { id, title } => {
        ensure! {
          !self.tasks.contains_key(id),
          state_error::TaskExists { id: *id },
        }

        self.tasks.insert(
          *id,
          Task {
            state: TaskState::Open,
            title: title.clone(),
          },
        );
      }
    }

    Ok(())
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

  #[test]
  fn apply() {
    let session = SessionId::generate();
    let task = TaskId::generate();

    let mut state = State::default();

    for event in [
      Event::TaskCreated {
        id: task,
        title: "foo".into(),
      },
      Event::SessionStarted {
        harness: "bar".parse().unwrap(),
        id: session,
        task,
      },
      Event::SessionEnded { id: session },
      Event::TaskClosed { id: task },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state,
      State {
        sessions: [(
          session,
          Session {
            harness: "bar".parse().unwrap(),
            state: SessionState::Ended,
            task,
          },
        )]
        .into(),
        tasks: [(
          task,
          Task {
            state: TaskState::Closed,
            title: "foo".into(),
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

    let session = SessionId::generate();
    let task = TaskId::generate();

    let created = Event::TaskCreated {
      id: task,
      title: "foo".into(),
    };

    let started = Event::SessionStarted {
      harness: "bar".parse().unwrap(),
      id: session,
      task,
    };

    let ended = Event::SessionEnded { id: session };

    let closed = Event::TaskClosed { id: task };

    case(
      std::slice::from_ref(&ended),
      &format!("session `{session}` not found"),
    );

    case(
      &[created.clone(), started.clone(), ended.clone(), ended],
      &format!("session `{session}` already ended"),
    );

    case(
      &[created.clone(), started.clone(), started.clone()],
      &format!("session `{session}` already exists"),
    );

    case(
      std::slice::from_ref(&started),
      &format!("task `{task}` not found"),
    );

    case(
      &[created.clone(), closed.clone(), started],
      &format!("task `{task}` is closed"),
    );

    case(
      &[created.clone(), closed.clone(), closed],
      &format!("task `{task}` is closed"),
    );

    case(
      &[created.clone(), created],
      &format!("task `{task}` already exists"),
    );
  }
}

use super::*;

impl Orchestrator {
  const ANSWER: usize = 8000;

  const MAX_CHILDREN: usize = 4;

  const MAX_DEPTH: usize = 2;

  pub fn acknowledge(&self, id: TaskId) -> Result {
    self.log().commit(|state| {
      let task = state.task(id)?;

      if matches!(task.delivery(), Some(Delivery::Acknowledged) | None) {
        return Ok(Commit::new());
      }

      let wake = task.wake().filter(|run| {
        state
          .runs()
          .get(run)
          .is_some_and(|run| run.state == RunState::Queued)
      });

      Ok(
        Commit::new()
          .event(Event::TaskAcknowledged { id })
          .events(wake.map(|id| Event::RunCancelled { id })),
      )
    })
  }

  pub async fn cancel_task(&self, id: TaskId) -> Result {
    let tasks = {
      let state = self.log().read();

      state.task(id)?;

      let mut tasks = vec![id];

      let mut index = 0;

      while let Some(task) = tasks.get(index) {
        let child = state.tasks()[task].child;

        tasks.extend(
          state
            .tasks()
            .iter()
            .filter(|(_, task)| task.parent == child)
            .map(|(id, _)| *id),
        );

        index += 1;
      }

      tasks
        .into_iter()
        .filter(|task| state.tasks()[task].state == TaskState::Running)
        .map(|task| (task, state.tasks()[&task].child))
        .collect::<Vec<(TaskId, ThreadId)>>()
    };

    for (task, child) in tasks {
      self.log().record(&Event::TaskEnded {
        id: task,
        state: TaskOutcome::Cancelled,
        wake: None,
      });

      let runs = self
        .log()
        .read()
        .runs_of(child)
        .filter(|(_, run)| run.state.is_active())
        .map(|(id, _)| id)
        .collect::<Vec<RunId>>();

      for run in runs {
        self.cancel(run).await.ok();
      }
    }

    Ok(())
  }

  pub(super) fn delegate(
    &self,
    command: CommandId,
    delegation: Delegation,
  ) -> Result<Response> {
    let Delegation {
      harness,
      parent,
      prompt,
      title,
      workspace,
    } = delegation;

    self.log().decide(|state| {
      self.0.harnesses.get(state.settings(), &harness)?;

      let current = state.thread(parent)?;

      let running = state
        .tasks()
        .values()
        .filter(|task| {
          task.parent == parent && task.state == TaskState::Running
        })
        .count();

      ensure! {
        Self::depth(state, parent) < Self::MAX_DEPTH,
        error::DelegationDepth { max: Self::MAX_DEPTH },
      }

      ensure! {
        running < Self::MAX_CHILDREN,
        error::DelegationLimit { max: Self::MAX_CHILDREN, thread: parent },
      }

      let mode = state
        .live_sessions(parent)
        .flat_map(|(_, session)| &session.options)
        .find(|option| option.category == Some(Category::Mode));

      let (task, thread) = (TaskId::generate(), ThreadId::generate());

      let isolated = workspace == Workspace::Worktree;

      let worktree = if isolated {
        self.0.worktrees.path(thread)
      } else {
        current.worktree.clone()
      };

      let add = isolated
        .then(|| Self::requested(command, thread, WorktreeRequest::default()));

      let (run, queued) =
        Prompt::new(Origin::Task { task }, prompt, Vec::new())?
          .queued(command, thread, harness);

      let response = Response::Delegated { run, task, thread };

      let commit = Commit::new()
        .event(Event::ThreadCreated {
          id: thread,
          parent: Some(parent),
          pending: isolated,
          project: current.project,
          title: title.clone(),
          worktree,
        })
        .and(add.unwrap_or_default())
        .events(mode.map(|option| Event::ThreadConfigured {
          id: thread,
          option: option.id.clone(),
          value: option.current.clone(),
        }))
        .and(queued)
        .event(Event::TaskCreated {
          child: thread,
          id: task,
          parent,
          parent_run: state.running(parent).map(|(id, _)| id),
          run,
          title,
        })
        .receipt(command, &response);

      Ok((response, commit))
    })
  }

  fn depth(state: &State, thread: ThreadId) -> usize {
    std::iter::successors(Some(thread), |thread| {
      state.threads().get(thread).and_then(|thread| thread.parent)
    })
    .count()
      - 1
  }

  fn finish_task(
    state: &State,
    id: TaskId,
    waiting: &[Waiter],
  ) -> Option<Commit> {
    let task = state
      .tasks()
      .get(&id)
      .filter(|task| task.state == TaskState::Running)?;

    let (_, run) = state.task_run(task)?;

    let outcome = match &run.state {
      RunState::Cancelled
      | RunState::Completed {
        stop_reason: StopReason::Cancelled,
      } => TaskOutcome::Cancelled,
      RunState::Completed { .. } => TaskOutcome::Completed {
        result: run
          .transcript
          .messages()
          .next_back()
          .unwrap_or_default()
          .chars()
          .take(Self::ANSWER)
          .collect(),
      },
      RunState::Failed { message } | RunState::Limited { message, .. } => {
        TaskOutcome::Failed {
          message: message.clone(),
        }
      }
      RunState::Queued | RunState::Running => return None,
    };

    let harness = state
      .threads()
      .get(&task.parent)
      .filter(|parent| {
        parent.is_open()
          && !waiting
            .iter()
            .any(|waiter| waiter.task == id && waiter.present(state))
      })
      .and_then(|parent| parent.harness.clone());

    let (wake, commit) = harness.map_or_else(
      || (None, Commit::new()),
      |harness| {
        let (run, commit) = Prompt::report(id, task, &outcome).queued(
          CommandId::derive(&[&id.to_string(), "wake"]),
          task.parent,
          harness,
        );

        (Some(run), commit)
      },
    );

    Some(commit.event(Event::TaskEnded {
      id,
      state: outcome,
      wake,
    }))
  }

  pub(super) fn finish_tasks(&self) {
    let waiting = self.0.waiting.lock().unwrap();

    let running = self
      .log()
      .read()
      .tasks()
      .iter()
      .filter(|(_, task)| task.state == TaskState::Running)
      .map(|(id, _)| *id)
      .collect::<Vec<TaskId>>();

    for id in running {
      self
        .log()
        .commit(|state| {
          Ok(Self::finish_task(state, id, &waiting).unwrap_or_default())
        })
        .report(format_args!("finish task `{id}`"));
    }
  }

  pub async fn wait_task(&self, id: TaskId, timeout: Duration) -> Result<bool> {
    let waiter = Waiter::new(&self.log().read(), id)?;

    let waiting = Waiting::new(waiter, &self.0.waiting);

    tokio::time::timeout(
      timeout,
      self.log().until(|state| {
        !waiter.present(state)
          || state
            .tasks()
            .get(&id)
            .is_none_or(|task| task.outcome().is_some())
      }),
    )
    .await
    .ok();

    drop(waiting);

    let finished = {
      let state = self.log().read();

      state.task(id)?.outcome().is_some() && waiter.present(&state)
    };

    if finished {
      self.acknowledge(id)?;
    }

    Ok(finished)
  }
}

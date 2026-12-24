use super::*;

impl Orchestrator {
  pub(super) const MISSED: &str =
    "missed a scheduled run because the server was not running at that time";

  const TICK: Duration = Duration::from_mins(1);

  pub(super) const WAITING: &str = "the previous run is still queued";

  fn admit(
    &self,
    state: &State,
    spec: &AutomationSpec,
    thread: Option<ThreadId>,
  ) -> Result {
    self.0.harnesses.get(state.settings(), &spec.harness)?;

    spec.prompt.parse::<PromptText>()?;

    if let Some(thread) = thread {
      Self::lock(state, thread, &spec.harness)?;
    }

    Ok(())
  }

  fn adopt(
    &self,
    state: &State,
    command: CommandId,
    id: AutomationId,
    spec: &AutomationSpec,
  ) -> (ThreadId, Commit) {
    let (thread, mut commit) = self.thread_created(
      state,
      command,
      spec.project,
      &spec.title,
      None,
      None,
    );

    commit
      .events
      .extend(spec.config.iter().map(|(option, value)| {
        Event::ThreadConfigured {
          id: thread,
          option: option.clone(),
          value: value.clone(),
        }
      }));

    commit.events.push(Event::AutomationThreaded { id, thread });

    (thread, commit)
  }

  pub(super) fn create_automation(
    &self,
    command: CommandId,
    spec: AutomationSpec,
    thread: Option<ThreadId>,
  ) -> Result<AutomationId> {
    self.log().decide(|state| {
      self.admit(state, &spec, thread)?;

      let id = AutomationId::generate();

      Ok((
        id,
        Commit::new()
          .event(Event::AutomationCreated {
            id,
            next: Self::upcoming(&spec.schedule)?,
            spec,
            thread,
          })
          .receipt(command, &Response::AutomationCreated { automation: id }),
      ))
    })
  }

  fn due(
    state: &State,
    id: AutomationId,
    due: Timestamp,
  ) -> Option<&Automation> {
    state
      .automations()
      .get(&id)
      .filter(|automation| automation.next() == Some(due))
  }

  fn fire(
    &self,
    state: &State,
    command: CommandId,
    id: AutomationId,
    due: Option<Timestamp>,
    now: Timestamp,
  ) -> Result<((ThreadId, RunId), Commit)> {
    let automation = state.automation(id)?;

    let AutomationSpec {
      harness,
      prompt,
      schedule,
      ..
    } = &automation.spec;

    let next = match due {
      Some(due) => schedule.advance(due, now, &Local),
      None if automation.paused() => None,
      None => schedule.next(now, &Local),
    };

    let home = state.home(automation);

    self.admit(state, &automation.spec, home)?;

    let (thread, commit) = home.map_or_else(
      || self.adopt(state, command, id, &automation.spec),
      |thread| (thread, Commit::new()),
    );

    let (run, queued) = Prompt::new(
      Origin::Automation { automation: id },
      prompt.clone(),
      Vec::new(),
    )?
    .queued(command, thread, harness.clone());

    let commit = commit
      .and(queued)
      .event(Event::AutomationTriggered {
        id,
        next,
        run,
        thread,
      })
      .receipt(command, &Response::AutomationTriggered { run, thread });

    Ok(((thread, run), commit))
  }

  fn next(state: &State) -> Option<Timestamp> {
    state
      .automations()
      .values()
      .filter_map(Automation::next)
      .chain(state.threads().values().filter_map(Thread::resuming))
      .chain(state.threads().values().filter_map(Thread::snoozed))
      .min()
  }

  pub(super) fn open_automation(
    &self,
    command: CommandId,
    id: AutomationId,
  ) -> Result<ThreadId> {
    self.log().decide(|state| {
      let automation = state.automation(id)?;

      if let Some(thread) = state.home(automation) {
        return Ok((thread, Commit::new()));
      }

      let (thread, commit) = self.adopt(state, command, id, &automation.spec);

      Ok((
        thread,
        commit.receipt(command, &Response::AutomationOpened { thread }),
      ))
    })
  }

  pub(super) fn pause_automation(
    &self,
    id: AutomationId,
    paused: bool,
  ) -> Result {
    if paused {
      return self.log().append(Event::AutomationPaused { id });
    }

    self.log().commit(|state| {
      let next = Self::upcoming(&state.automation(id)?.spec.schedule)?;

      Ok(Commit::new().event(Event::AutomationResumed { id, next }))
    })
  }

  pub(super) fn run_automation(
    &self,
    command: CommandId,
    id: AutomationId,
  ) -> Result<(ThreadId, RunId)> {
    self
      .log()
      .decide(|state| self.fire(state, command, id, None, Timestamp::now()))
  }

  pub(super) async fn schedule(self) {
    let mut state = self.state();

    loop {
      let now = Timestamp::now();

      self.tick(now);

      let next = Self::next(&state.borrow());

      let delay = match next {
        Some(next) if next <= now => self.0.timing.poll,
        Some(next) => next.saturating_duration_since(now).min(Self::TICK),
        None => Self::TICK,
      };

      tokio::time::timeout(
        delay,
        state.wait_for(|state| Self::next(state) != next),
      )
      .await
      .ok();
    }
  }

  fn skipped(
    id: AutomationId,
    automation: &Automation,
    due: Timestamp,
    now: Timestamp,
    reason: String,
  ) -> Event {
    Event::AutomationSkipped {
      id,
      next: automation.spec.schedule.advance(due, now, &Local),
      reason,
    }
  }

  pub(super) fn tick(&self, now: Timestamp) {
    let woke = self
      .log()
      .read()
      .threads()
      .iter()
      .filter(|(_, thread)| thread.snoozed().is_some_and(|until| until <= now))
      .map(|(id, _)| *id)
      .collect::<Vec<ThreadId>>();

    for id in woke {
      self
        .log()
        .append(Event::ThreadWoke { id })
        .report(format_args!("wake thread `{id}`"));
    }

    let resuming = self
      .log()
      .read()
      .threads()
      .iter()
      .filter(|(_, thread)| thread.resuming().is_some_and(|at| at <= now))
      .map(|(id, _)| *id)
      .collect::<Vec<ThreadId>>();

    for id in resuming {
      let result = self.log().commit(|state| {
        if state.thread(id)?.resuming().is_none_or(|at| at > now) {
          return Ok(Commit::new());
        }

        Self::continued(state, CommandId::generate(), id)
      });

      result.report(format_args!("resume thread `{id}`"));
    }

    let due = self
      .log()
      .read()
      .automations()
      .iter()
      .filter_map(|(id, automation)| {
        automation
          .next()
          .filter(|next| *next <= now)
          .map(|next| (*id, next))
      })
      .collect::<Vec<(AutomationId, Timestamp)>>();

    for (id, due) in due {
      let result = self
        .log()
        .commit(|state| {
          let Some(automation) = Self::due(state, id, due) else {
            return Ok(Commit::new());
          };

          let reason = if automation.spec.schedule.missed(now, &Local) {
            Self::MISSED
          } else if Self::waiting(state, id, automation) {
            Self::WAITING
          } else {
            let (_, commit) =
              self.fire(state, CommandId::generate(), id, Some(due), now)?;

            return Ok(commit);
          };

          Ok(Commit::new().event(Self::skipped(
            id,
            automation,
            due,
            now,
            reason.into(),
          )))
        })
        .or_else(|error| {
          self.log().commit(|state| {
            Ok(Commit::new().events(Self::due(state, id, due).map(
              |automation| {
                Self::skipped(
                  id,
                  automation,
                  due,
                  now,
                  ErrorChain(&error).to_string(),
                )
              },
            )))
          })
        });

      result.report(format_args!("run automation `{id}`"));
    }
  }

  fn upcoming(schedule: &Schedule) -> Result<Option<Timestamp>> {
    let next = schedule.next(Timestamp::now(), &Local);

    ensure! {
      next.is_some(),
      error::ScheduleExpired,
    }

    Ok(next)
  }

  pub(super) fn update_automation(
    &self,
    id: AutomationId,
    spec: AutomationSpec,
  ) -> Result {
    self.log().commit(|state| {
      let automation = state.automation(id)?;

      self.admit(state, &spec, state.home(automation))?;

      let next = if automation.paused() {
        None
      } else if automation.spec.schedule == spec.schedule {
        automation.next()
      } else {
        Self::upcoming(&spec.schedule)?
      };

      Ok(Commit::new().event(Event::AutomationUpdated { id, next, spec }))
    })
  }

  fn waiting(state: &State, id: AutomationId, automation: &Automation) -> bool {
    state.home(automation).is_some_and(|thread| {
      state.runs_of(thread).any(|(_, run)| {
        run.state == RunState::Queued
          && run.origin == Origin::Automation { automation: id }
      })
    })
  }
}

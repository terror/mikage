use super::*;

impl Orchestrator {
  pub(super) fn active(&self, thread: ThreadId) -> Option<RunId> {
    self.log().read().running(thread).map(|(id, _)| id)
  }

  pub async fn cancel(&self, id: RunId) -> Result {
    let run = self.log().decide(|state| {
      let run = state.run(id)?.clone();

      let commit = match run.state {
        RunState::Cancelled
        | RunState::Completed { .. }
        | RunState::Failed { .. }
        | RunState::Limited { .. } => {
          return error::RunNotRunning { id }.fail();
        }
        RunState::Queued => Commit::new().event(Event::RunCancelled { id }),
        RunState::Running => Commit::new(),
      };

      Ok((run, commit))
    })?;

    if run.state == RunState::Queued {
      if run.steer
        && let Some(session) = self.live(run.thread)
      {
        self.session(session)?.interrupt(id).ok();
      }

      return Ok(());
    }

    let session = run.session.context(error::RunNotRunning { id })?;

    self.decline(session).await;

    self.session(session)?.interrupt(id).ok();

    Ok(())
  }

  pub(super) fn cancel_queue(state: &State, thread: ThreadId) -> Vec<Event> {
    state
      .queue(thread)
      .into_iter()
      .map(|(run, _)| Event::RunCancelled { id: run })
      .collect()
  }

  pub(super) fn cancel_queued(&self, thread: ThreadId) -> Result {
    self.log().commit(|state| {
      Ok(Commit::new().events(Self::cancel_queue(state, thread)))
    })
  }

  pub(super) fn continued(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    let current = state.thread(thread)?;

    let harness = current
      .harness
      .clone()
      .context(error::NotLimited { id: thread })?;

    let reopened = Self::reopened(state, command, thread)?;

    let resumed = if current.paused() {
      Self::resumed(state, command, thread)?
    } else {
      Commit::new()
    };

    let (_, queued) = Prompt::continuation().queued(command, thread, harness);

    Ok(reopened.and(resumed).and(queued))
  }

  async fn decline(&self, session: SessionId) {
    let approvals = self
      .log()
      .read()
      .pending_approvals()
      .filter(|(_, approval)| approval.session == session)
      .map(|(approval, _)| approval)
      .collect::<Vec<ApprovalId>>();

    for approval in approvals {
      self
        .resolve(approval, ApprovalResponse::Declined)
        .await
        .ok();
    }
  }

  async fn deliver(
    &self,
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    prompt: Prompt,
  ) -> Result<RunId> {
    let steer = prompt.steers();

    let active = steer.then(|| self.active(thread)).flatten();

    let declining = prompt.is_user() && !steer;

    let run = self.queue(command, thread, harness, prompt)?;

    if let Some(active) = active {
      self.steer(active, run).await;
    }

    if declining && let Some(session) = self.live(thread) {
      self.decline(session).await;
    }

    Ok(run)
  }

  pub(super) fn edit_run(
    &self,
    id: RunId,
    text: String,
    attachments: Vec<Attachment>,
  ) -> Result {
    let prompt = Prompt::new(Origin::User, text, attachments)?;

    self.log().commit(|state| {
      state.unsteered(id)?;

      Ok(Commit::new().event(prompt.edited(id)))
    })
  }

  pub(super) async fn end_turn(&self, run: RunId) {
    self.expire(run);

    self.flush(run);

    self.0.streams.finish(run);

    self
      .0
      .worktrees
      .checkpoint_end(run)
      .await
      .report(format_args!("checkpoint the end of run `{run}`"));
  }

  fn expire(&self, run: RunId) {
    let approvals = self
      .log()
      .read()
      .pending_approvals()
      .filter(|(_, approval)| approval.run == Some(run))
      .map(|(id, _)| id)
      .collect::<Vec<ApprovalId>>();

    for id in approvals {
      self.log().record(&Event::ApprovalExpired {
        id,
        reason: "turn ended".into(),
      });
    }
  }

  pub(super) fn finish(&self, run: RunId, outcome: TurnOutcome) {
    let limited = matches!(outcome, TurnOutcome::Limited { .. });

    let finished = Self::finished(run, outcome);

    let result = self.log().commit(|state| {
      let held = if limited {
        Self::held(state, state.run(run)?.thread)
      } else {
        None
      };

      Ok(Commit::new().event(finished.clone()).events(held))
    });

    result.report(format_args!("record {finished:?}"));
  }

  pub(super) fn finished(run: RunId, outcome: TurnOutcome) -> Event {
    match outcome {
      TurnOutcome::Completed { stop_reason } => Event::RunCompleted {
        id: run,
        stop_reason,
        transcript: Transcript::default(),
      },
      TurnOutcome::Failed { message } => Event::RunFailed {
        id: run,
        message,
        transcript: Transcript::default(),
      },
      TurnOutcome::Limited { message, resets } => Event::RunLimited {
        id: run,
        message,
        resets,
        transcript: Transcript::default(),
      },
    }
  }

  pub(super) fn flush(&self, run: RunId) {
    let flushed = self
      .0
      .streams
      .flush(run)
      .report(format_args!("flush run `{run}`"));

    if flushed == Some(true) {
      self.0.writer.queue_summaries(run);
    }
  }

  fn held(state: &State, thread: ThreadId) -> Option<Event> {
    if state.queue(thread).is_empty() || state.threads()[&thread].paused() {
      return None;
    }

    Some(Event::QueuePaused { thread })
  }

  pub(super) async fn message(
    &self,
    command: CommandId,
    from: ThreadId,
    thread: ThreadId,
    text: String,
    interrupt: bool,
  ) -> Result<RunId> {
    let harness = self
      .log()
      .thread(thread)?
      .harness
      .context(error::ThreadNoHarness { id: thread })?;

    let mode = if interrupt {
      SendMode::Steer
    } else {
      SendMode::Queue
    };

    let prompt =
      Prompt::new(Origin::Agent { thread: from }, text, Vec::new())?.mode(mode);

    self.deliver(command, thread, harness, prompt).await
  }

  fn queue(
    &self,
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    prompt: Prompt,
  ) -> Result<RunId> {
    self.log().decide(|state| {
      self.0.harnesses.get(state.settings(), &harness)?;

      Self::lock(state, thread, &harness)?;

      let reopened = Self::reopened(state, command, thread)?;

      let user = prompt.is_user();

      let resumed = if user && state.threads()[&thread].paused() {
        Self::resumed(state, command, thread)?
      } else {
        Commit::new()
      };

      let titled = user && Writer::untitled(state, thread, &prompt);

      let (run, queued) = prompt.queued(command, thread, harness.clone());

      let title = titled.then(|| {
        Effect::Title {
          harness,
          run,
          thread,
        }
        .enqueue(command)
      });

      Ok((
        run,
        reopened
          .and(resumed)
          .and(queued)
          .effects(title)
          .receipt(command, &Response::RunQueued { run }),
      ))
    })
  }

  pub(super) async fn resolve(
    &self,
    id: ApprovalId,
    response: ApprovalResponse,
  ) -> Result {
    let session = self
      .log()
      .read()
      .approvals()
      .get(&id)
      .map(|approval| approval.session);

    self.log().append(Event::ApprovalResolved {
      id,
      response: response.clone(),
    })?;

    let session = session
      .and_then(|session| self.session(session).ok())
      .context(error::ApprovalNotLive { id })?;

    session.respond(id, response).await?;

    Ok(())
  }

  pub(crate) fn resume(&self, command: CommandId, thread: ThreadId) -> Result {
    self
      .log()
      .commit(|state| Self::resumed(state, command, thread))
  }

  pub(crate) fn resume_limited(
    &self,
    command: CommandId,
    thread: ThreadId,
    when: ResumeWhen,
  ) -> Result {
    self.log().commit(|state| {
      state.thread(thread)?;

      let (_, limit) = state
        .limit(thread)
        .context(error::NotLimited { id: thread })?;

      match (when, limit) {
        (ResumeWhen::AtReset, UsageLimit::Resets { at }) => {
          Ok(Commit::new().event(Event::QueueResuming { at, thread }))
        }
        (ResumeWhen::AtReset, UsageLimit::Resuming { .. }) => Ok(Commit::new()),
        (ResumeWhen::AtReset, UsageLimit::Unknown) => {
          error::ResetUnknown { id: thread }.fail()
        }
        (ResumeWhen::Never, UsageLimit::Resuming { .. }) => {
          Ok(Commit::new().event(Self::unscheduled(state, thread)))
        }
        (
          ResumeWhen::Never,
          UsageLimit::Resets { .. } | UsageLimit::Unknown,
        ) => error::NotResuming { id: thread }.fail(),
        (ResumeWhen::Now, _) => Self::continued(state, command, thread),
      }
    })
  }

  fn resumed(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    let current = state.thread(thread)?;

    ensure!(current.paused(), error::QueueNotPaused { id: thread });

    let turns = current.harness.iter().flat_map(|harness| {
      state.queue(thread).into_iter().map(|(run, _)| {
        Effect::StartTurn {
          harness: harness.clone(),
          run,
          thread,
        }
        .enqueue(command)
      })
    });

    Ok(
      Commit::new()
        .effects(turns)
        .event(Event::QueueResumed { thread }),
    )
  }

  pub(crate) async fn rewind(
    &self,
    command: CommandId,
    run: RunId,
    files: bool,
  ) -> Result {
    let (sender, receiver) = oneshot::channel();

    self.0.rewinding.lock().unwrap().insert(command, sender);

    self
      .log()
      .commit(|state| {
        state.rewindable(run)?;

        let thread = state.run(run)?.thread;

        let checkpoint = if files {
          let path = &state.thread(thread)?.worktree;

          ensure! {
            self.0.worktrees.own(state, None, path).is_some(),
            error::WorktreeNotOwned { path },
          }

          Some(state.revertible(run)?.into())
        } else {
          None
        };

        let effect = Effect::Rewind { checkpoint, thread };

        Ok(
          Commit::new()
            .effect(effect.enqueue(command))
            .event(Event::ThreadRewound { run, thread }),
        )
      })
      .inspect_err(|_| {
        self.0.rewinding.lock().unwrap().remove(&command);
      })?;

    match receiver.await {
      Ok(Err(message)) => error::Rewind { message }.fail(),
      Ok(Ok(())) | Err(_) => Ok(()),
    }
  }

  fn running(&self, session: SessionId) -> Option<RunId> {
    self.log().read().session_run(session).map(|(id, _)| id)
  }

  pub async fn send(
    &self,
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    text: String,
    attachments: Vec<Attachment>,
    mode: SendMode,
  ) -> Result<RunId> {
    let prompt = Prompt::new(Origin::User, text, attachments)?.mode(mode);

    self.deliver(command, thread, harness, prompt).await
  }

  fn since(state: &State, thread: ThreadId, run: RunId) -> Option<RunId> {
    match state.runs().get(&run) {
      Some(Run { fresh: true, .. }) => Some(run),
      _ => state.since(thread),
    }
  }

  pub(crate) fn start(
    &self,
    session: SessionId,
    run: RunId,
    text: &str,
    attachments: Vec<Attachment>,
  ) -> Result<Start> {
    let Some(live) = self.0.sessions.get(session) else {
      return Ok(Start::Over);
    };

    let turn = self.log().decide(|state| {
      let refuse = |start| Ok((Err(start), Commit::new()));

      let Some((current, thread)) = state
        .sessions()
        .get(&session)
        .filter(|session| session.state == SessionState::Running)
        .and_then(|session| {
          Some((session, state.threads().get(&session.thread)?))
        })
      else {
        return refuse(Start::Over);
      };

      if state.session_run(session).is_some() {
        return refuse(Start::Busy);
      }

      if self.0.worktrees.leased(&thread.worktree) {
        return refuse(Start::Leased(thread.worktree.clone()));
      }

      let turn = match state.runs().get(&run) {
        Some(queued) if queued.state == RunState::Queued => TurnInput {
          attachments: queued.attachments.clone(),
          run,
          text: queued.prompt.clone(),
        },
        Some(_) => return refuse(Start::Withdrawn),
        None => TurnInput {
          attachments,
          run,
          text: text.into(),
        },
      };

      if current.since != Self::since(state, current.thread, run) {
        return refuse(Start::Stale);
      }

      let started = Event::RunStarted {
        id: run,
        prompt: turn.text.clone(),
        session,
      };

      Ok((Ok(turn), Commit::new().event(started)))
    })?;

    let turn = match turn {
      Err(start) => return Ok(start),
      Ok(turn) => turn,
    };

    if live.start_turn(turn).is_err() {
      self.log().append(Event::RunFailed {
        id: run,
        message: "session supervisor exited".into(),
        transcript: Transcript::default(),
      })?;
    }

    Ok(Start::Started)
  }

  pub(super) async fn start_turn(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
  ) -> Vec<Event> {
    let run = loop {
      self.idle(thread).await;

      let (first, since) = {
        let state = self.log().read();

        if state.threads().get(&thread).is_some_and(Thread::paused) {
          return Vec::new();
        }

        let Some(first) = state.queue(thread).first().map(|(id, _)| *id) else {
          return Vec::new();
        };

        (first, Self::since(&state, thread, first))
      };

      let session = match self.live(thread) {
        Some(session) => Ok(session),
        None => match self
          .start_session_until(thread, harness, since, self.withdrawn(first))
          .await
        {
          Err(Error::SessionAbandoned { .. }) => return Vec::new(),
          session => session,
        },
      };

      let Some((run, prompt, attachments)) = self
        .log()
        .read()
        .queue(thread)
        .first()
        .map(|(id, run)| (*id, run.prompt.clone(), run.attachments.clone()))
      else {
        return Vec::new();
      };

      let started = match session {
        Ok(session) => {
          self
            .0
            .worktrees
            .checkpoint(thread, run)
            .await
            .report(format_args!("checkpoint run `{run}`"));

          let started = self.start(session, run, &prompt, attachments);

          if matches!(started, Ok(Start::Stale)) {
            self.end(session).await;
          }

          started
        }
        Err(error) => Err(error),
      };

      match started {
        Ok(Start::Busy | Start::Over | Start::Stale | Start::Withdrawn) => {}
        Ok(Start::Leased(path)) => self.0.worktrees.released(&path).await,
        Ok(Start::Started) => break run,
        Err(error) => {
          return vec![Event::RunFailed {
            id: run,
            message: ErrorChain(&error).to_string(),
            transcript: Transcript::default(),
          }];
        }
      }
    };

    self
      .log()
      .until(|state| {
        state
          .runs()
          .get(&run)
          .is_none_or(|run| run.state != RunState::Running)
      })
      .await;

    Vec::new()
  }

  async fn steer(&self, active: RunId, run: RunId) {
    let (session, turn) = {
      let state = self.log().read();

      let Some(queued) = state.runs().get(&run) else {
        return;
      };

      (
        state.runs().get(&active).and_then(|active| active.session),
        TurnInput {
          attachments: queued.attachments.clone(),
          run,
          text: queued.prompt.clone(),
        },
      )
    };

    let live = session
      .and_then(|session| self.session(session).ok())
      .filter(|live| live.capabilities().contains(Capability::Steer));

    let (Some(session), Some(live)) = (session, live) else {
      self.cancel(active).await.ok();
      return;
    };

    self.decline(session).await;

    live.steer(active, turn).ok();
  }

  pub(crate) async fn steer_run(
    &self,
    command: CommandId,
    id: RunId,
  ) -> Result {
    let active = self.log().decide(|state| {
      let thread = state.run(id)?.thread;

      let resumed = if state.thread(thread)?.paused() {
        Self::resumed(state, command, thread)?
      } else {
        Commit::new()
      };

      Ok((
        state.running(thread).map(|(active, _)| active),
        resumed.event(Event::RunSteered { id }),
      ))
    })?;

    if let Some(active) = active {
      self.steer(active, id).await;
    }

    Ok(())
  }

  pub(super) async fn stop(&self, id: RunId) -> Result {
    self.log().commit(|state| {
      let run = state.run(id)?;

      ensure! {
        run.state == RunState::Running,
        error::RunNotRunning { id },
      }

      let thread = run.thread;

      Ok(Commit::new().events(Self::held(state, thread)))
    })?;

    self.cancel(id).await
  }

  pub(super) fn stream(
    &self,
    session: SessionId,
    run: RunId,
    event: AgentEvent,
  ) {
    if self.running(session) == Some(run)
      && self.0.streams.push(run, session, event)
    {
      self.flush(run);
    }
  }

  fn unscheduled(state: &State, thread: ThreadId) -> Event {
    if state.queue(thread).is_empty() {
      Event::QueueResumed { thread }
    } else {
      Event::QueuePaused { thread }
    }
  }

  pub(super) fn wake(
    &self,
    session: SessionId,
    run: RunId,
    prompt: String,
  ) -> Result {
    self.log().commit(|state| {
      let Some(thread) =
        state.sessions().get(&session).map(|session| session.thread)
      else {
        return Ok(Commit::new());
      };

      let checkpoint = state
        .runs_of(thread)
        .rfind(|(_, run)| !run.state.is_active() && run.session.is_some())
        .and_then(|(_, run)| run.end.clone())
        .map(|checkpoint| Event::RunCheckpointed {
          checkpoint,
          id: run,
        });

      let unscheduled = state
        .threads()
        .get(&thread)
        .and_then(Thread::resuming)
        .map(|_| Self::unscheduled(state, thread));

      Ok(
        Commit::new()
          .events(unscheduled)
          .event(Event::RunQueued {
            attachments: Vec::new(),
            fresh: false,
            id: run,
            origin: Origin::Harness,
            prompt: prompt.clone(),
            steer: false,
            thread,
          })
          .events(checkpoint)
          .event(Event::RunStarted {
            id: run,
            prompt,
            session,
          }),
      )
    })
  }

  async fn withdrawn(&self, run: RunId) {
    self
      .log()
      .until(|state| {
        state
          .runs()
          .get(&run)
          .is_none_or(|run| run.state != RunState::Queued)
      })
      .await;
  }
}

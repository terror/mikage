use super::*;

impl Orchestrator {
  pub async fn configure(
    &self,
    thread: ThreadId,
    option: String,
    value: String,
  ) -> Result {
    self.decide(&Command::Configure {
      option: option.clone(),
      thread,
      value,
    })?;

    let Some(id) = self.live(thread) else {
      return Ok(());
    };

    let (_guard, session) = self.configuring(id).await?;

    let Some(value) = self.log().thread(thread)?.config.remove(&option) else {
      return Ok(());
    };

    let options = session.configure(option, value).await?;

    self
      .log()
      .append(Event::SessionConfigured { id, options })?;

    Ok(())
  }

  async fn configuring(
    &self,
    id: SessionId,
  ) -> Result<(OwnedMutexGuard<()>, Arc<dyn Session>)> {
    self
      .0
      .sessions
      .configure(id)
      .await
      .context(error::SessionNotLive { id })
  }

  fn defaults(&self, thread: ThreadId, harness: &HarnessName) -> Result {
    self.log().commit(|state| {
      let current = state.thread(thread)?;

      let events = state
        .settings()
        .config(Some(current.project), harness)
        .into_iter()
        .filter(|(option, value)| match current.config.get(option) {
          None => true,
          Some(chosen) => {
            current.parent.is_some() && Access::within(value, chosen)
          }
        })
        .map(|(option, value)| Event::ThreadConfigured {
          id: thread,
          option,
          value,
        });

      Ok(Commit::new().events(events))
    })
  }

  pub(super) async fn end(&self, id: SessionId) {
    if let Some(session) = self.0.sessions.remove(id) {
      session.close().await;
    }

    self
      .log()
      .until(|state| {
        state
          .sessions()
          .get(&id)
          .is_none_or(|session| session.state != SessionState::Running)
      })
      .await;
  }

  pub(crate) async fn end_session(&self, id: SessionId) -> Result {
    ensure! {
      self.0.sessions.contains(id),
      error::SessionNotLive { id },
    }

    self.end(id).await;

    Ok(())
  }

  pub(super) fn history(
    state: &State,
    thread: ThreadId,
    since: Option<RunId>,
  ) -> Option<String> {
    let conversation = state.conversation(thread);

    let inherited = conversation
      .iter()
      .take_while(|(_, run)| run.thread != thread)
      .count();

    let (inherited, own) = conversation.split_at(inherited);

    let source = state
      .threads()
      .get(&thread)
      .and_then(|thread| thread.fork.as_ref())
      .filter(|fork| fork.side);

    let since_forked = source
      .into_iter()
      .flat_map(|fork| {
        state
          .runs_of(fork.thread)
          .filter(|(id, run)| !run.rewound && !fork.runs.contains(id))
      })
      .collect::<Vec<(RunId, &Run)>>();

    let turns = inherited
      .iter()
      .chain(&since_forked)
      .chain(own)
      .copied()
      .skip_while(|(id, _)| since.is_some_and(|since| since != *id))
      .map(|(_, run)| run)
      .filter(|run| {
        matches!(
          run.state,
          RunState::Completed { .. }
            | RunState::Failed { .. }
            | RunState::Limited { .. }
            | RunState::Running
        )
      })
      .map(|run| HandoffTurn {
        messages: run.transcript.messages().collect(),
        prompt: if run.origin == Origin::Harness {
          ""
        } else {
          &run.prompt
        },
        running: run.state == RunState::Running,
      })
      .collect::<Vec<HandoffTurn>>();

    if turns.is_empty() {
      return None;
    }

    Some(
      Handoff {
        side: source.is_some(),
        turns,
      }
      .render(),
    )
  }

  pub(super) fn live(&self, thread: ThreadId) -> Option<SessionId> {
    self
      .running_sessions(thread)
      .into_iter()
      .find(|id| self.0.sessions.contains(*id))
  }

  pub(super) fn lock(
    state: &State,
    thread: ThreadId,
    harness: &HarnessName,
  ) -> Result {
    let current = state.thread(thread)?;

    if let Some(locked) = &current.harness
      && locked != harness
    {
      return error::HarnessLocked {
        harness: locked.clone(),
        thread,
      }
      .fail();
    }

    Ok(())
  }

  async fn restore_choices(
    &self,
    id: SessionId,
    thread: ThreadId,
    options: &[ConfigOption],
  ) -> Result {
    let mut choices = self
      .log()
      .thread(thread)?
      .config
      .into_keys()
      .collect::<Vec<String>>();

    choices.sort_by_key(|choice| {
      !options.iter().any(|option| {
        option.id == *choice && option.category == Some(Category::Model)
      })
    });

    for choice in choices {
      let (_guard, session) = self.configuring(id).await?;

      let (value, options) = {
        let state = self.log().read();

        (
          state.thread(thread)?.config.get(&choice).cloned(),
          state.sessions()[&id].options.clone(),
        )
      };

      let Some(value) = value else {
        continue;
      };

      let Some((mode, value)) = options
        .iter()
        .find(|option| option.id == choice)
        .and_then(|option| {
          option
            .ceiling(&value)
            .filter(|value| *value != option.current)
            .map(|value| {
              (option.category == Some(Category::Mode), value.to_owned())
            })
        })
      else {
        continue;
      };

      let configured = session.configure(choice, value).await;

      let options = if mode {
        Some(configured?)
      } else {
        configured.report(format_args!("restore a choice of thread `{thread}`"))
      };

      if let Some(options) = options {
        self
          .log()
          .append(Event::SessionConfigured { id, options })?;
      }
    }

    Ok(())
  }

  async fn run_session(
    self,
    grant: Option<Grant>,
    id: SessionId,
    events: mpsc::UnboundedReceiver<ProviderEvent>,
    session: Arc<dyn Session>,
  ) {
    tokio::spawn(self.clone().supervise(grant, id, events, session))
      .await
      .ok();

    self.0.sessions.remove(id);

    self
      .session_over(id)
      .report(format_args!("end session `{id}`"));
  }

  pub(super) fn running_sessions(&self, thread: ThreadId) -> Vec<SessionId> {
    self
      .log()
      .read()
      .live_sessions(thread)
      .map(|(id, _)| id)
      .collect()
  }

  pub(super) fn session(&self, id: SessionId) -> Result<Arc<dyn Session>> {
    self
      .0
      .sessions
      .get(id)
      .context(error::SessionNotLive { id })
  }

  pub(super) fn session_over(&self, id: SessionId) -> Result {
    self.log().commit(|state| {
      let run = state
        .session_run(id)
        .map(|(run, _)| Self::finished(run, TurnOutcome::session_ended()));

      Ok(Commit::new().events(run).event(Event::SessionEnded { id }))
    })
  }

  #[cfg(any(test, feature = "fixture"))]
  pub async fn start_session(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
  ) -> Result<SessionId> {
    self
      .log()
      .until(|state| {
        state
          .threads()
          .get(&thread)
          .is_none_or(|thread| !thread.worktree_state.pending())
      })
      .await;

    let since = self.log().read().since(thread);

    self
      .start_session_until(thread, harness, since, std::future::pending())
      .await
  }

  pub(super) async fn start_session_until(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
    since: Option<RunId>,
    abandon: impl Future<Output = ()>,
  ) -> Result<SessionId> {
    self
      .log()
      .until(|state| {
        let Some(current) = state.threads().get(&thread) else {
          return true;
        };

        state
          .threads()
          .iter()
          .filter(|(other, open)| {
            **other != thread && open.worktree == current.worktree
          })
          .all(|(_, open)| !open.worktree_state.pending())
          && state.live_sessions(thread).next().is_none()
      })
      .await;

    let Thread {
      harness: locked,
      project,
      worktree,
      ..
    } = self.0.worktrees.ensure(thread).await?;

    Self::lock(&self.log().read(), thread, harness)?;

    let harness = self
      .0
      .harnesses
      .get(self.log().read().settings(), harness)?;

    let (resume, history) = {
      let state = self.log().read();

      let resume = state
        .sessions()
        .values()
        .rfind(|session| {
          session.thread == thread
            && session.harness == harness.name
            && session.since == since
        })
        .and_then(|session| session.native.clone())
        .map(|native| Resume {
          cost: state.spent(&native),
          native,
        });

      (resume, Self::history(&state, thread, since))
    };

    let id = SessionId::generate();

    let grant = self
      .0
      .tools
      .get()
      .and_then(Option::as_ref)
      .map(|tools| Grant::issue(tools, project, thread, id, &harness));

    let open = self.0.harnesses.open(OpenSession {
      cwd: worktree,
      harness: harness.clone(),
      history,
      log: self.0.data.join(Self::LOGS).join(format!("{id}.log")),
      mcp: grant.as_ref().map(Grant::mcp),
      resume,
      servers: self.0.harnesses.servers(self.log().read().settings()),
    });

    tokio::pin!(abandon);

    let opened = tokio::select! {
      opened = open => opened,
      () = &mut abandon => return error::SessionAbandoned { thread }.fail(),
    };

    let Opened {
      events,
      native,
      options,
      session,
    } = opened?;

    let session = Arc::<dyn Session>::from(session);

    self.0.sessions.start(
      id,
      session.clone(),
      self.clone().run_session(grant, id, events, session.clone()),
      || {
        self.log().append(Event::SessionStarted {
          capabilities: session.capabilities().clone(),
          harness: harness.name.clone(),
          id,
          native: Some(native),
          since,
          thread,
        })
      },
    )?;

    let stale = self
      .log()
      .read()
      .harnesses()
      .get(&harness.name)
      .is_some_and(|probe| probe.status != ProbeStatus::Ready);

    if stale {
      self.0.harnesses.check(harness.clone());
    }

    if !options.is_empty() {
      self.log().append(Event::SessionConfigured {
        id,
        options: options.clone(),
      })?;
    }

    if locked.is_none() {
      self.defaults(thread, &harness.name)?;
    }

    let restored = tokio::select! {
      restored = self.restore_choices(id, thread, &options) => restored,
      () = abandon => error::SessionAbandoned { thread }.fail(),
    };

    if let Err(error) = restored {
      self.end(id).await;
      return Err(error);
    }

    Ok(id)
  }

  async fn supervise(
    self,
    grant: Option<Grant>,
    id: SessionId,
    mut events: mpsc::UnboundedReceiver<ProviderEvent>,
    session: Arc<dyn Session>,
  ) {
    let mut flush = tokio::time::interval(self.0.timing.flush);

    loop {
      let event = tokio::select! {
        event = events.recv() => event,
        _ = flush.tick() => {
          for run in self.0.streams.of(id) {
            self.flush(run);
          }

          continue;
        }
      };

      let Some(event) = event else {
        break;
      };

      match event {
        ProviderEvent::Commands { commands } => {
          let changed = self
            .log()
            .read()
            .sessions()
            .get(&id)
            .is_none_or(|session| session.commands != commands);

          if changed {
            self.log().record(&Event::SessionCommands { commands, id });
          }
        }
        ProviderEvent::Configured { options } => {
          self.log().record(&Event::SessionConfigured { id, options });
        }
        ProviderEvent::ItemDelta { event, run } => self.stream(id, run, event),
        ProviderEvent::Jobs { jobs } => {
          self.log().record(&Event::SessionJobs { id, jobs });
        }
        ProviderEvent::Quota { quota } => {
          let changed = {
            let state = self.log().read();

            state.sessions().get(&id).is_none_or(|session| {
              state
                .quotas()
                .get(&session.harness)
                .is_none_or(|entry| entry.quota != quota)
            })
          };

          if changed {
            self.log().record(&Event::QuotaUpdated {
              at: Timestamp::now(),
              quota,
              session: id,
            });
          }
        }
        ProviderEvent::RequestOpened { ask, request, run } => {
          let requested = self.log().commit(|state| {
            ensure! {
              state
                .session_run(id)
                .is_some_and(|(running, _)| running == run),
              error::RunNotRunning { id: run },
            }

            Ok(Commit::new().event(Event::ApprovalRequested {
              detail: ask.detail,
              id: request,
              input: ask.input,
              options: ask.options,
              session: id,
              title: ask.title,
            }))
          });

          if requested.is_err() {
            session
              .respond(request, ApprovalResponse::Declined)
              .await
              .ok();
          }
        }
        ProviderEvent::TurnEnded { outcome, run } => {
          self.end_turn(run).await;

          self.finish(run, outcome);
        }
        ProviderEvent::TurnStarted { notice, run } => {
          let notice =
            notice.unwrap_or_else(|| "Continued on its own".to_owned());

          let woken = self
            .wake(id, run, notice)
            .report(format_args!("start run `{run}`"));

          if woken.is_none() {
            session.interrupt(run).ok();
          }
        }
        ProviderEvent::TurnSteered { next, outcome, run } => {
          self.end_turn(run).await;

          let finished = Self::finished(run, outcome);

          let thread = self
            .log()
            .read()
            .runs()
            .get(&next)
            .filter(|run| run.state == RunState::Queued)
            .map(|run| run.thread);

          let Some(thread) = thread else {
            self.log().record(&finished);
            continue;
          };

          self
            .0
            .worktrees
            .checkpoint(thread, next)
            .await
            .report(format_args!("checkpoint run `{next}`"));

          let started = self.log().commit(|state| {
            let started = state
              .runs()
              .get(&next)
              .filter(|run| run.state == RunState::Queued)
              .map(|run| Event::RunStarted {
                id: next,
                prompt: run.prompt.clone(),
                session: id,
              });

            Ok(Commit::new().event(finished.clone()).events(started))
          });

          if started.is_err() {
            self.log().record(&finished);
          }
        }
        ProviderEvent::Used { run, usage } => {
          self.log().record(&Event::UsageRecorded {
            at: Timestamp::now(),
            run,
            usage,
          });
        }
      }
    }

    drop(grant);
  }
}

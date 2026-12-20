use super::*;

const PAUSE: u64 = 600;

const TITLE: usize = 60;

pub(crate) struct Stage {
  pub(crate) diffs: HashMap<ThreadId, Vec<FileDiff>>,
  pub(crate) model: mikage_protocol::State,
  pub(crate) outbox: Outbox,
  pub(crate) scripts: HashMap<RunId, VecDeque<(u64, Beat)>>,
  pub(crate) sequence: u64,
  pub(crate) streams: HashMap<RunId, Transcript>,
  pub(crate) turns: HashMap<RunId, Vec<FileDiff>>,
}

impl Stage {
  fn active(&self, thread: ThreadId) -> Option<RunId> {
    self
      .model
      .runs()
      .iter()
      .find(|(_, run)| run.thread == thread && run.state == RunState::Running)
      .map(|(id, _)| *id)
  }

  pub(crate) fn advance(&mut self, run: RunId) -> Option<(RunId, u64)> {
    if let Some(delay) = self.step(run) {
      return Some((run, delay));
    }

    let thread = self.model.runs().get(&run)?.thread;

    self.promote(thread, unix_ms())
  }

  fn automate(
    &mut self,
    action: AutomationAction,
    id: AutomationId,
    now: i64,
  ) -> Option<(RunId, u64)> {
    let automation = self.model.automations().get(&id)?.clone();

    let next = automation
      .spec
      .schedule
      .next(Timestamp::from(now), &Utc)
      .filter(|_| !automation.paused);

    match action {
      AutomationAction::Delete => {
        self.emit(Event::AutomationDeleted { id }, now);
      }
      AutomationAction::Pause => {
        self.emit(Event::AutomationPaused { id }, now);
      }
      AutomationAction::Resume => {
        let next = automation.spec.schedule.next(Timestamp::from(now), &Utc);

        self.emit(Event::AutomationResumed { id, next }, now);
      }
      AutomationAction::Run => {
        let spec = automation.spec;

        let started = self.create(
          None,
          spec.config,
          spec.harness,
          spec.project,
          Prompt {
            attachments: Vec::new(),
            text: spec.prompt,
          },
          now,
        )?;

        let thread = self.model.runs().get(&started.0)?.thread;

        self.emit(
          Event::AutomationTriggered {
            id,
            next,
            run: started.0,
            thread,
          },
          now,
        );

        return Some(started);
      }
    }

    None
  }

  fn cancel(&mut self, run: RunId, now: i64) -> Option<(RunId, u64)> {
    self.scripts.remove(&run);

    let data = self.model.runs().get(&run)?;

    let thread = data.thread;

    if data.state == RunState::Queued {
      self.emit(Event::RunCancelled { id: run }, now);
      return None;
    }

    let session = data.session?;

    let pending = self
      .model
      .pending_approvals()
      .filter(|(_, approval)| approval.session == session)
      .map(|(id, _)| *id)
      .collect::<Vec<ApprovalId>>();

    for id in pending {
      self.emit(
        Event::ApprovalExpired {
          id,
          reason: "run cancelled".into(),
        },
        now,
      );
    }

    let transcript = self.streams.remove(&run).unwrap_or_default();

    self.emit(
      Event::RunCompleted {
        id: run,
        stop_reason: StopReason::Cancelled,
        transcript,
      },
      now,
    );

    self.promote(thread, now)
  }

  pub(crate) fn change(&mut self, run: RunId, diffs: Vec<FileDiff>, now: i64) {
    let Some(thread) = self.model.runs().get(&run).map(|run| run.thread) else {
      return;
    };

    let turn = self.turns.entry(run).or_default();

    for diff in &diffs {
      match turn.iter_mut().find(|current| current.path == diff.path) {
        Some(current) => current.clone_from(diff),
        None => turn.push(diff.clone()),
      }
    }

    let current = self.diffs.entry(thread).or_default();

    for diff in diffs {
      match current.iter_mut().find(|current| current.path == diff.path) {
        Some(current) => *current = diff,
        None => current.push(diff),
      }
    }

    let files = current.iter().map(FileDiff::change).collect();

    self.emit(
      Event::WorktreeChanged {
        files,
        thread,
        uncommitted: true,
      },
      now,
    );
  }

  fn commit(
    &mut self,
    message: Option<String>,
    push: bool,
    thread: ThreadId,
    now: i64,
  ) {
    let Some(title) = self
      .model
      .threads()
      .get(&thread)
      .map(|thread| thread.title.clone())
    else {
      return;
    };

    let message = message
      .filter(|message| !message.trim().is_empty())
      .unwrap_or(title);

    let committing = self.emit(
      Event::WorktreeCommitting {
        message,
        push,
        thread,
      },
      now,
    );

    if committing {
      self.emit(
        Event::WorktreeCommitted {
          commit: script::COMMIT.into(),
          pushed: push,
          thread,
        },
        now,
      );
    }
  }

  fn create(
    &mut self,
    base: Option<String>,
    config: BTreeMap<String, String>,
    harness: HarnessName,
    project: ProjectId,
    prompt: Prompt,
    now: i64,
  ) -> Option<(RunId, u64)> {
    let thread = ThreadId::generate();

    let title = prompt
      .text
      .lines()
      .next()
      .unwrap_or_default()
      .chars()
      .take(TITLE)
      .collect::<String>();

    let created = self.emit(
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: true,
        project,
        worktree: script::worktree(&title),
        title,
      },
      now,
    );

    if !created {
      return None;
    }

    self.outbox.send(Message::Select(Selection::Thread(thread)));

    let mut defaults = self.model.settings().config(Some(project), &harness);

    defaults.extend(config);

    for (option, value) in defaults {
      self.emit(
        Event::ThreadConfigured {
          id: thread,
          option,
          value,
        },
        now,
      );
    }

    self.emit(
      Event::WorktreeAdded {
        base: Some(base.unwrap_or_else(|| "main".into())),
        branch: Some(format!("mikage/{thread}")),
        remote: Some(script::REMOTE.into()),
        thread,
      },
      now,
    );

    self.start(thread, harness, prompt, false, now)
  }

  pub(crate) fn diff(&mut self, run: RunId, now: i64) {
    let files = self
      .turns
      .get(&run)
      .map_or_default(|turn| turn.iter().map(FileDiff::change).collect());

    self.emit(
      Event::RunDiffed {
        checkpoint: format!("{run}-end"),
        files,
        id: run,
      },
      now,
    );
  }

  pub(crate) fn emit(&mut self, event: Event, at: i64) -> bool {
    if let Err(error) = self.model.apply(&event) {
      self.outbox.send(Message::Error(error.to_string()));
      return false;
    }

    self.sequence += 1;

    self
      .outbox
      .send(Message::Notification(Notification::Event(Record {
        at: Some(Timestamp::from(at)),
        event,
        sequence: self.sequence,
      })));

    true
  }

  fn end(&mut self, session: SessionId, now: i64) -> Option<(RunId, u64)> {
    let thread = self.model.sessions().get(&session)?.thread;

    if let Some(run) = self.running(session) {
      self.scripts.remove(&run);

      let transcript = self.streams.remove(&run).unwrap_or_default();

      self.emit(
        Event::RunFailed {
          id: run,
          message: "session ended".into(),
          transcript,
        },
        now,
      );
    }

    self.emit(Event::SessionEnded { id: session }, now);

    self.promote(thread, now)
  }

  pub(crate) fn handle(&mut self, request: Request) -> Option<(RunId, u64)> {
    let now = unix_ms();

    match request {
      Request::Automate { action, automation } => {
        return self.automate(action, automation, now);
      }
      Request::Branches(project) => {
        self.outbox.send(Message::Branches(
          project,
          script::BRANCHES.map(String::from).to_vec(),
          Some(script::BRANCHES[0].into()),
        ));
      }
      Request::Cancel(run) => return self.cancel(run, now),
      Request::Close { sessions, thread } => {
        for id in sessions {
          self.emit(Event::SessionEnded { id }, now);
        }

        self.emit(Event::ThreadClosed { id: thread }, now);
      }
      Request::Commit {
        message,
        push,
        thread,
      } => self.commit(message, push, thread, now),
      Request::Configure {
        option,
        thread,
        value,
      } => {
        self.emit(
          Event::ThreadConfigured {
            id: thread,
            option,
            value,
          },
          now,
        );
      }
      Request::Create {
        base,
        config,
        harness,
        project,
        prompt,
      } => return self.create(base, config, harness, project, prompt, now),
      Request::Diff(thread, options) => {
        let diffs = match options.scope {
          DiffScope::Turn { run } => self.turns.get(&run),
          DiffScope::Changes | DiffScope::Uncommitted => {
            self.diffs.get(&thread)
          }
        };

        let diffs = diffs.cloned().unwrap_or_default();

        self.outbox.send(Message::Diff(thread, options, Ok(diffs)));
      }
      Request::EndSession(session) => return self.end(session, now),
      Request::Files(project, thread) => {
        let files = script::FILES.map(String::from).to_vec();
        self.outbox.send(Message::Files((project, thread), files));
      }
      Request::Open(root) => {
        let id = ProjectId::generate();

        let name = root.file_name().unwrap_or(root.as_str()).to_owned();

        if self.emit(Event::ProjectCreated { id, name, root }, now) {
          self.outbox.send(Message::Select(Selection::Project(id)));
        }
      }
      Request::Pin { pinned, thread } => {
        let event = if pinned {
          Event::ThreadPinned { id: thread }
        } else {
          Event::ThreadUnpinned { id: thread }
        };

        self.emit(event, now);
      }
      Request::Probe(harness) => {
        let probes = self
          .model
          .harnesses()
          .iter()
          .filter(|(name, _)| {
            harness.as_ref().is_none_or(|harness| harness == *name)
          })
          .map(|(name, probe)| (name.clone(), probe.clone()))
          .collect::<Vec<(HarnessName, Probe)>>();

        for (harness, probe) in probes {
          self.emit(Event::HarnessProbed { harness, probe }, now);
        }
      }
      Request::Rename { thread, title } => {
        self.emit(Event::ThreadRenamed { id: thread, title }, now);
      }
      Request::Reschedule { automation, spec } => {
        let current = self.model.automations().get(&automation)?;

        let next = if current.paused {
          None
        } else if current.spec.schedule == spec.schedule {
          current.next
        } else {
          spec.schedule.next(Timestamp::from(now), &Utc)
        };

        self.emit(
          Event::AutomationUpdated {
            id: automation,
            next,
            spec,
          },
          now,
        );
      }
      Request::Resolve { approval, response } => {
        return self.resolve(approval, response, now);
      }
      Request::Resume(thread) => {
        self.emit(Event::QueueResumed { thread }, now);

        return self.promote(thread, now);
      }
      Request::Rewind { run, .. } => {
        if let Some(thread) = self.model.runs().get(&run).map(|run| run.thread)
        {
          self.emit(Event::ThreadRewound { run, thread }, now);
        }
      }
      Request::Schedule(spec) => {
        let next = spec.schedule.next(Timestamp::from(now), &Utc);

        self.emit(
          Event::AutomationCreated {
            id: AutomationId::generate(),
            next,
            spec,
          },
          now,
        );
      }
      Request::Scratch => {
        let id = self.model.scratch().or_else(|| {
          let id = ProjectId::generate();

          self
            .emit(
              Event::ScratchCreated {
                id,
                root: "/scratch".into(),
              },
              now,
            )
            .then_some(id)
        });

        if let Some(id) = id {
          self.outbox.send(Message::Select(Selection::Project(id)));
        }
      }
      Request::Send {
        harness,
        interrupt,
        prompt,
        thread,
      } => {
        let active = interrupt.then(|| self.active(thread)).flatten();

        let started = self.start(thread, harness, prompt, interrupt, now);

        let promoted = active.and_then(|run| self.cancel(run, now));

        return promoted.or(started);
      }
      Request::Settings(changes) => {
        for change in changes {
          self.emit(change.into(), now);
        }
      }
      Request::SignIn { harness, .. } => {
        if let Some(probe) = self.model.harnesses().get(&harness).cloned() {
          self.emit(
            Event::HarnessProbed {
              harness,
              probe: Probe {
                status: ProbeStatus::Ready,
                ..probe
              },
            },
            now,
          );
        }
      }
      Request::Stop(run) => return self.stop(run, now),
      Request::View { run, thread } => {
        self.emit(Event::ThreadViewed { run, thread }, now);
      }
    }

    None
  }

  pub(crate) fn new(outbox: Outbox) -> Self {
    Self {
      diffs: HashMap::new(),
      model: mikage_protocol::State::default(),
      outbox,
      scripts: HashMap::new(),
      sequence: 0,
      streams: HashMap::new(),
      turns: HashMap::new(),
    }
  }

  pub(crate) fn next(&self, run: RunId) -> Option<u64> {
    self.scripts.get(&run)?.front().map(|(delay, _)| *delay)
  }

  fn paused(&self, thread: ThreadId) -> bool {
    self
      .model
      .threads()
      .get(&thread)
      .is_some_and(|thread| thread.paused)
  }

  fn promote(&mut self, thread: ThreadId, now: i64) -> Option<(RunId, u64)> {
    if self.active(thread).is_some() || self.paused(thread) {
      return None;
    }

    let (run, prompt) = self
      .model
      .queue(thread)
      .first()
      .map(|(id, run)| (*id, run.prompt.clone()))?;

    let session = self
      .model
      .sessions()
      .iter()
      .find(|(_, session)| {
        session.thread == thread && session.state == SessionState::Running
      })
      .map(|(id, _)| *id)?;

    if !self.emit(
      Event::RunCheckpointed {
        checkpoint: run.to_string(),
        id: run,
      },
      now,
    ) || !self.emit(
      Event::RunStarted {
        id: run,
        prompt,
        session,
      },
      now,
    ) {
      return None;
    }

    self.streams.insert(run, Transcript::default());

    Some((run, self.next(run)?))
  }

  fn resolve(
    &mut self,
    approval: ApprovalId,
    response: ApprovalResponse,
    now: i64,
  ) -> Option<(RunId, u64)> {
    let session = self.model.approvals().get(&approval)?.session;

    let declined = match &response {
      ApprovalResponse::Answered { .. } => false,
      ApprovalResponse::Declined => true,
      ApprovalResponse::Selected { option } => option == script::REJECT,
    };

    if !self.emit(
      Event::ApprovalResolved {
        id: approval,
        response,
      },
      now,
    ) {
      return None;
    }

    let run = self.running(session)?;

    if declined {
      self.scripts.insert(run, script::declined());
    }

    Some((run, PAUSE))
  }

  fn running(&self, session: SessionId) -> Option<RunId> {
    self
      .model
      .runs()
      .iter()
      .find(|(_, run)| {
        run.session == Some(session) && run.state == RunState::Running
      })
      .map(|(id, _)| *id)
  }

  fn schedule(
    &mut self,
    run: RunId,
    prompt: String,
    schedule: Schedule,
    title: String,
    now: i64,
  ) {
    let Some(thread) = self.model.runs().get(&run).map(|run| run.thread) else {
      return;
    };

    let Some((project, Some(harness))) = self
      .model
      .threads()
      .get(&thread)
      .map(|thread| (thread.project, thread.harness.clone()))
    else {
      return;
    };

    let next = schedule.next(Timestamp::from(now), &Utc);

    self.emit(
      Event::AutomationCreated {
        id: AutomationId::generate(),
        next,
        spec: AutomationSpec {
          config: BTreeMap::new(),
          destination: Destination::Thread { thread },
          harness,
          project,
          prompt,
          schedule,
          title,
        },
      },
      now,
    );
  }

  fn session(
    &mut self,
    thread: ThreadId,
    harness: HarnessName,
    now: i64,
  ) -> Option<SessionId> {
    let running = self
      .model
      .sessions()
      .iter()
      .find(|(_, session)| {
        session.thread == thread && session.state == SessionState::Running
      })
      .map(|(id, _)| *id);

    if running.is_some() {
      return running;
    }

    let id = SessionId::generate();

    let options = script::options(&harness);

    let started = self.emit(
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness,
        id,
        native: None,
        thread,
      },
      now,
    );

    if !started {
      return None;
    }

    self.emit(Event::SessionConfigured { id, options }, now);

    self.emit(
      Event::SessionCommands {
        commands: script::commands(),
        id,
      },
      now,
    );

    Some(id)
  }

  fn start(
    &mut self,
    thread: ThreadId,
    harness: HarnessName,
    prompt: Prompt,
    steer: bool,
    now: i64,
  ) -> Option<(RunId, u64)> {
    let Prompt { attachments, text } = prompt;

    let project = self.model.threads().get(&thread)?.project;

    let script = match AutomationDraft::request(&text) {
      Some(request) => script::setup(request),
      None => script::turn(&self.model.projects().get(&project)?.name, &text),
    };

    self.session(thread, harness, now)?;

    if self.paused(thread) {
      self.emit(Event::QueueResumed { thread }, now);
    }

    let run = RunId::generate();

    let queued = self.emit(
      Event::RunQueued {
        attachments,
        id: run,
        origin: Origin::User,
        prompt: text,
        steer,
        thread,
      },
      now,
    );

    if !queued {
      return None;
    }

    self.scripts.insert(run, script);

    self.promote(thread, now)
  }

  pub(crate) fn step(&mut self, run: RunId) -> Option<u64> {
    let (_, beat) = self.scripts.get_mut(&run)?.pop_front()?;

    let now = unix_ms();

    match beat {
      Beat::Ask(title) => {
        let session = self.model.runs().get(&run)?.session?;

        self.emit(
          Event::ApprovalRequested {
            detail: ToolDetail::default(),
            id: ApprovalId::generate(),
            input: false,
            options: script::approvals(),
            session,
            title,
          },
          now,
        );

        return None;
      }
      Beat::Change(diffs) => self.change(run, diffs, now),
      Beat::Schedule {
        prompt,
        schedule,
        title,
      } => self.schedule(run, prompt, schedule, title, now),
      Beat::Complete => {
        self.scripts.remove(&run);

        let transcript = self.streams.remove(&run).unwrap_or_default();

        self.diff(run, now);

        self.emit(
          Event::RunCompleted {
            id: run,
            stop_reason: StopReason::EndTurn,
            transcript,
          },
          now,
        );

        return None;
      }
      Beat::Update(event) => self.update(run, event),
    }

    self.next(run)
  }

  fn stop(&mut self, run: RunId, now: i64) -> Option<(RunId, u64)> {
    let thread = self
      .model
      .runs()
      .get(&run)
      .filter(|run| run.state == RunState::Running)?
      .thread;

    if !self.model.queue(thread).is_empty() && !self.paused(thread) {
      self.emit(Event::QueuePaused { thread }, now);
    }

    self.cancel(run, now)
  }

  pub(crate) fn tail(&mut self, run: RunId, events: Vec<AgentEvent>) {
    let Some(session) = self.model.runs().get(&run).and_then(|run| run.session)
    else {
      return;
    };

    let transcript = self.streams.entry(run).or_default();

    for event in events {
      transcript.push(event);
    }

    let transcript = transcript.clone();

    self
      .outbox
      .send(Message::Notification(Notification::Tail(Tail {
        run,
        session,
        transcript,
      })));
  }

  fn update(&mut self, run: RunId, event: AgentEvent) {
    let Some(session) = self.model.runs().get(&run).and_then(|run| run.session)
    else {
      return;
    };

    self.streams.entry(run).or_default().push(event.clone());

    self
      .outbox
      .send(Message::Notification(Notification::Update(Update {
        event,
        run,
        session,
      })));
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn script() {
    let (sender, receiver) = mpsc::channel();

    let mut stage = Stage::new(Outbox {
      sender,
      waker: None,
    });

    let (thread, live) = script::seed(&mut stage, 1_800_000_000_000);

    for run in live {
      while stage.step(run).is_some() {}
    }

    let (run, _) = stage
      .handle(Request::Send {
        harness: mikage_protocol::Settings::HARNESS.parse().unwrap(),
        interrupt: false,
        prompt: Prompt {
          attachments: Vec::new(),
          text: "foo".into(),
        },
        thread,
      })
      .unwrap();

    while stage.step(run).is_some() {}

    let session = stage.model.runs()[&run].session;

    let (approval, _) = stage
      .model
      .pending_approvals()
      .find(|(_, approval)| Some(approval.session) == session)
      .unwrap();

    stage.handle(Request::Resolve {
      approval: *approval,
      response: ApprovalResponse::Selected {
        option: "allow".into(),
      },
    });

    while stage.step(run).is_some() {}

    assert_eq!(
      stage.model.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
    );

    assert_eq!(
      stage.handle(Request::Commit {
        message: None,
        push: true,
        thread,
      }),
      None,
    );

    assert_eq!(
      stage.model.threads()[&thread].commit,
      Some(CommitState::Committed {
        commit: script::COMMIT.into(),
        pushed: true,
      }),
    );

    let send = |stage: &mut Stage, interrupt: bool| {
      stage.handle(Request::Send {
        harness: mikage_protocol::Settings::HARNESS.parse().unwrap(),
        interrupt,
        prompt: Prompt {
          attachments: Vec::new(),
          text: "foo".into(),
        },
        thread,
      })
    };

    let (first, _) = send(&mut stage, false).unwrap();

    assert_eq!(send(&mut stage, false), None);

    assert_eq!(send(&mut stage, false), None);

    let waiting = |stage: &Stage| {
      stage
        .model
        .runs()
        .iter()
        .filter(|(_, run)| {
          run.thread == thread && run.state == RunState::Queued
        })
        .map(|(id, _)| *id)
        .collect::<Vec<RunId>>()
    };

    let queued = waiting(&stage);

    assert_eq!(stage.handle(Request::Cancel(queued[0])), None);

    let (steered, _) = send(&mut stage, true).unwrap();

    assert_eq!(waiting(&stage).len(), 1);

    assert_eq!(
      (
        stage.model.runs()[&steered].steer,
        [first, queued[0], queued[1], steered]
          .map(|run| stage.model.runs()[&run].state.clone())
      ),
      (
        true,
        [
          RunState::Completed {
            stop_reason: StopReason::Cancelled,
          },
          RunState::Cancelled,
          RunState::Queued,
          RunState::Running,
        ],
      ),
    );

    let stopped = |stage: &mut Stage, run: RunId| {
      stage.handle(Request::Stop(run));
      stage.paused(thread)
    };

    assert!(stopped(&mut stage, steered));

    assert_eq!(stage.model.runs()[&queued[1]].state, RunState::Queued);

    send(&mut stage, false);

    assert!(!stage.paused(thread));

    let last = waiting(&stage)[0];

    assert!(stopped(&mut stage, queued[1]));

    stage.handle(Request::Resume(thread));

    assert!(!stage.paused(thread));

    assert!(!stopped(&mut stage, last));

    let (ended, _) = send(&mut stage, false).unwrap();

    let session = stage.model.runs()[&ended].session.unwrap();

    stage.handle(Request::EndSession(session));

    assert_eq!(
      [queued[1], last, ended]
        .map(|run| stage.model.runs()[&run].state.clone()),
      [
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
        RunState::Failed {
          message: "session ended".into(),
        },
      ],
    );

    let mut mirror = State::new();

    for message in receiver.try_iter() {
      mirror.receive(message, 0);
    }

    assert_eq!(mirror.error, None);

    assert_eq!(mirror.model, stage.model);
  }
}

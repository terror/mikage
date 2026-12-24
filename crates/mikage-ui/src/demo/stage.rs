use super::*;

#[cfg(test)]
mod tests;

const PAUSE: u64 = 600;

const TITLE_DELAY: u64 = 900;

type Result<T = (), E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

pub(crate) struct Stage {
  pub(crate) branches: Vec<String>,
  pub(crate) committed: HashMap<ThreadId, BTreeSet<String>>,
  pub(crate) diffs: HashMap<ThreadId, Vec<FileDiff>>,
  pub(crate) model: mikage_protocol::State,
  pub(crate) outbox: Outbox,
  pub(crate) scripts: HashMap<RunId, VecDeque<(u64, Beat)>>,
  pub(crate) sequence: u64,
  pub(crate) started: Option<CloneId>,
  pub(crate) streams: HashMap<RunId, Transcript>,
  pub(crate) summaries: HashMap<RunId, Vec<(usize, String)>>,
  pub(crate) turns: HashMap<RunId, Vec<FileDiff>>,
}

impl Stage {
  const CLONE: [(CloneStage, Option<u8>); 5] = [
    (CloneStage::Counting, None),
    (CloneStage::Receiving, Some(25)),
    (CloneStage::Receiving, Some(70)),
    (CloneStage::Resolving, Some(100)),
    (CloneStage::CheckingOut, Some(100)),
  ];

  pub(crate) const CLONE_STEP: u64 = 400;

  fn active(&self, thread: ThreadId) -> Option<RunId> {
    self.model.running(thread).map(|(id, _)| id)
  }

  pub(crate) fn advance(&mut self, run: RunId) -> Option<Wake> {
    if let Some(wake) = self.step(run) {
      return Some(wake);
    }

    let thread = self.model.runs().get(&run)?.thread;

    let promoted = self.promote(thread, unix_ms());

    self.report(promoted)
  }

  fn branches(&self, thread: Option<ThreadId>) -> Response {
    let branch = thread
      .and_then(|thread| self.model.threads().get(&thread)?.branch.clone());

    let default = script::BRANCHES[0].to_owned();

    let branches = branch
      .iter()
      .cloned()
      .chain(script::BRANCHES.map(String::from))
      .chain(self.branches.iter().cloned())
      .fold(Vec::new(), |mut branches, branch| {
        if !branches.contains(&branch) {
          branches.push(branch);
        }

        branches
      });

    Response::Branches {
      branches,
      current: branch.or_else(|| Some(default.clone())),
      default: Some(default.clone()),
      occupied: thread.map(|_| default).into_iter().collect(),
    }
  }

  fn cancel(&mut self, run: RunId, now: i64) -> Result<Option<Wake>> {
    let Run { state, thread, .. } = self.model.run(run)?;

    let thread = *thread;

    if *state == RunState::Queued {
      self.record(Event::RunCancelled { id: run }, now)?;
      self.scripts.remove(&run);
      return Ok(None);
    }

    if *state != RunState::Running {
      return Err(Self::idle(run).into());
    }

    self.settle(run, now, |transcript| Event::RunCompleted {
      id: run,
      stop_reason: StopReason::Cancelled,
      transcript,
    });

    self.promote(thread, now)
  }

  pub(crate) fn change(&mut self, run: RunId, diffs: Vec<FileDiff>, now: i64) {
    let Some(thread) = self.model.runs().get(&run).map(|run| run.thread) else {
      return;
    };

    Self::merge(self.turns.entry(run).or_default(), diffs.clone());

    if let Some(committed) = self.committed.get_mut(&thread) {
      for diff in &diffs {
        committed.remove(&diff.path);
      }
    }

    let current = self.diffs.entry(thread).or_default();

    Self::merge(current, diffs);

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

  fn cleanup(&mut self, now: i64) -> Result<CleanupId> {
    let threads = self
      .model
      .threads()
      .iter()
      .filter(|(_, thread)| {
        (thread.archived || !thread.is_open())
          && thread.worktree_state == WorktreeState::Ready
      })
      .map(|(id, thread)| (*id, thread.worktree.clone()))
      .collect::<Vec<(ThreadId, Utf8PathBuf)>>();

    let id = CleanupId::generate();

    self.record(
      Event::CleanupStarted {
        entries: Vec::new(),
        id,
        threads: threads.iter().map(|(thread, _)| *thread).collect(),
      },
      now,
    )?;

    for (thread, path) in threads {
      self.record(
        Event::WorktreeCleaned {
          cleanup: id,
          entry: CleanupEntry {
            outcome: CleanupOutcome::Removed { bytes: 412_000_000 },
            path,
            thread,
          },
        },
        now,
      )?;
    }

    Ok(id)
  }

  fn clear(&mut self, thread: ThreadId, now: i64) -> Result {
    let queued = self
      .model
      .queue(thread)
      .into_iter()
      .map(|(run, _)| run)
      .collect::<Vec<RunId>>();

    for id in queued {
      self.record(Event::RunCancelled { id }, now)?;
    }

    if let Some(run) = self.active(thread) {
      self.cancel(run, now)?;
    }

    let sessions = self
      .model
      .live_sessions(thread)
      .map(|(id, _)| id)
      .collect::<Vec<SessionId>>();

    for session in sessions {
      self.end(session, now)?;
    }

    Ok(())
  }

  fn close(&mut self, thread: ThreadId, now: i64) -> Result {
    self.clear(thread, now)?;

    self.record(Event::ThreadClosed { id: thread }, now)
  }

  fn commit(
    &mut self,
    files: Option<Vec<String>>,
    message: Option<String>,
    publish: Publish,
    thread: ThreadId,
    now: i64,
  ) -> Result {
    self.record(
      Event::WorktreeCommitting {
        message: message.filter(|message| !message.trim().is_empty()),
        publish,
        thread,
      },
      now,
    )?;

    let files = files.unwrap_or_else(|| {
      self
        .diff_files(thread, DiffScope::Uncommitted)
        .into_iter()
        .map(|diff| diff.path)
        .collect()
    });

    self.committed.entry(thread).or_default().extend(files);

    self.emit(
      Event::WorktreeCommitted {
        commit: script::COMMIT.into(),
        pushed: publish != Publish::Commit,
        thread,
      },
      now,
    );

    if !self.diff_files(thread, DiffScope::Uncommitted).is_empty()
      && let Some(files) = self
        .model
        .threads()
        .get(&thread)
        .map(|thread| thread.changes.clone())
    {
      self.emit(
        Event::WorktreeChanged {
          files,
          thread,
          uncommitted: true,
        },
        now,
      );
    }

    if publish == Publish::PullRequest {
      self.emit(
        Event::PullRequestOpened {
          pull_request: script::pull_request(),
          thread,
        },
        now,
      );
    }

    Ok(())
  }

  fn create(&mut self, new: NewThread, now: i64) -> Result<Option<Wake>> {
    let NewThread {
      config,
      draft,
      harness,
      placement,
      project,
      prompt,
    } = new;

    let title = PromptText::title(&prompt.text, &prompt.attachments);

    let thread =
      self.thread(config, &harness, placement, project, title, now)?;

    self.outbox.send(Message::Created { draft, thread });

    let (_, wake) =
      self.start(thread, harness, prompt, Origin::User, false, now)?;

    Ok(wake)
  }

  fn delete(&mut self, thread: ThreadId, now: i64) -> Result {
    self.clear(thread, now)?;

    self.record(Event::ThreadDeleted { id: thread }, now)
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

  fn diff_files(&self, thread: ThreadId, scope: DiffScope) -> Vec<FileDiff> {
    let diffs = match scope {
      DiffScope::Turn { run } => self.turns.get(&run),
      DiffScope::Changes | DiffScope::Uncommitted => self.diffs.get(&thread),
    };

    let committed = self
      .committed
      .get(&thread)
      .filter(|_| scope == DiffScope::Uncommitted);

    diffs
      .into_iter()
      .flatten()
      .filter(|diff| {
        committed.is_none_or(|committed| !committed.contains(&diff.path))
      })
      .cloned()
      .collect()
  }

  fn edit(
    &mut self,
    attachments: Vec<Attachment>,
    run: RunId,
    text: String,
    now: i64,
  ) -> Result {
    let thread = self.model.run(run)?.thread;

    let project = self.model.thread(thread)?.project;

    let script =
      script::Topic::of(&self.model.project(project)?.name, &text).turn();

    self.record(
      Event::RunEdited {
        attachments,
        id: run,
        prompt: text,
      },
      now,
    )?;

    self.scripts.insert(run, script);

    Ok(())
  }

  pub(crate) fn emit(&mut self, event: Event, at: i64) -> bool {
    let recorded = self.record(event, at).map(|()| true);

    self.report(recorded)
  }

  fn end(&mut self, session: SessionId, now: i64) -> Result<Option<Wake>> {
    if let Some(run) = self.running(session) {
      self.settle(run, now, |transcript| Event::RunFailed {
        id: run,
        message: "session ended".into(),
        transcript,
      });
    }

    self.record(Event::SessionEnded { id: session }, now)?;

    self.promote(self.model.sessions()[&session].thread, now)
  }

  fn execute(
    &mut self,
    command: Command,
    now: i64,
  ) -> (std::result::Result<Response, String>, Option<Wake>) {
    let answer = command.answer();

    match self.run(command, now) {
      Ok((response, wake)) => {
        debug_assert_eq!(ResponseKind::from(&response), answer);
        (Ok(response), wake)
      }
      Err(refusal) => (Err(refusal.to_string()), None),
    }
  }

  pub(crate) fn flush(&mut self, run: RunId, now: i64) {
    let items = self
      .streams
      .get(&run)
      .map_or_default(|transcript| transcript.items().to_vec());

    for (index, item) in items.into_iter().enumerate() {
      self.emit(Event::ItemUpdated { index, item, run }, now);
    }
  }

  fn fork(
    &mut self,
    maker: Option<ThreadId>,
    run: Option<RunId>,
    thread: ThreadId,
    now: i64,
  ) -> Result<ThreadId> {
    let source = self.model.thread(thread)?.clone();

    let run = run.or_else(|| self.model.forkable(thread)).ok_or_else(|| {
      format!("thread `{thread}` has no finished run to fork")
    })?;

    let id = ThreadId::generate();

    let title = format!("{} fork", source.title);

    let branch = self.named(source.project, &title, id);

    self.record_all(
      vec![
        Event::ThreadCreated {
          id,
          parent: None,
          pending: true,
          project: source.project,
          title,
          worktree: script::worktree(&id.to_string()),
        },
        Event::ThreadForked { id, maker, run },
        Event::WorktreeAdded {
          base: source.base,
          branch: Some(branch),
          remote: source.remote,
          thread: id,
        },
      ],
      now,
    )?;

    Ok(id)
  }

  pub(crate) fn handle(&mut self, request: Request) -> Option<Wake> {
    let now = unix_ms();

    match request {
      Request::Command(command) => {
        let (result, wake) = self.execute(command.clone(), now);

        self.outbox.send(Message::Reply { command, result });

        wake
      }
      Request::Create(new) => {
        let (draft, prompt) = (new.draft, new.prompt.clone());

        self.create(new, now).unwrap_or_else(|refusal| {
          self.outbox.send(Message::Unsent {
            draft,
            error: refusal.to_string(),
            prompt,
          });

          None
        })
      }
      Request::Visit { command, from } => {
        let (result, wake) = self.execute(command.clone(), now);

        self.outbox.send(Message::Visited {
          command,
          from,
          result,
        });

        wake
      }
    }
  }

  fn home(&mut self, id: AutomationId, now: i64) -> Result<ThreadId> {
    let automation = self.model.automation(id)?.clone();

    if let Some(live) = self.model.home(&automation) {
      return Ok(live);
    }

    let spec = automation.spec;

    let thread = self.thread(
      spec.config,
      &spec.harness,
      Placement::Worktree { base: None },
      spec.project,
      spec.title,
      now,
    )?;

    self.record(Event::AutomationThreaded { id, thread }, now)?;

    Ok(thread)
  }

  fn idle(run: RunId) -> String {
    format!("run `{run}` is not running")
  }

  fn merge(current: &mut Vec<FileDiff>, diffs: Vec<FileDiff>) {
    for diff in diffs {
      match current.iter_mut().find(|current| current.path == diff.path) {
        Some(current) => *current = diff,
        None => current.push(diff),
      }
    }
  }

  fn named(&self, project: ProjectId, title: &str, thread: ThreadId) -> String {
    self.model.settings().branch_prefix(Some(project)).name(
      title,
      thread,
      |name| self.model.branch_taken(name),
    )
  }

  pub(crate) fn new(outbox: Outbox) -> Self {
    Self {
      branches: Vec::new(),
      committed: HashMap::new(),
      diffs: HashMap::new(),
      model: mikage_protocol::State::default(),
      outbox,
      scripts: HashMap::new(),
      sequence: 0,
      started: None,
      streams: HashMap::new(),
      summaries: HashMap::new(),
      turns: HashMap::new(),
    }
  }

  pub(crate) fn next(&self, run: RunId) -> Option<Wake> {
    self
      .scripts
      .get(&run)?
      .front()
      .map(|(delay, _)| Wake { delay: *delay, run })
  }

  fn open(&mut self, root: Utf8PathBuf, now: i64) -> Result<ProjectId> {
    let existing = self
      .model
      .projects()
      .iter()
      .find(|(_, project)| project.root == root)
      .map(|(id, _)| *id);

    if let Some(existing) = existing {
      return Ok(existing);
    }

    let id = ProjectId::generate();

    let name = root.file_name().unwrap_or(root.as_str()).to_owned();

    self.record(Event::ProjectCreated { id, name, root }, now)?;

    Ok(id)
  }

  fn pause(&mut self, id: AutomationId, paused: bool, now: i64) -> Result {
    let schedule = &self.model.automation(id)?.spec.schedule;

    let event = if paused {
      Event::AutomationPaused { id }
    } else {
      Event::AutomationResumed {
        id,
        next: schedule.next(Timestamp::from(now), &Utc),
      }
    };

    self.record(event, now)
  }

  fn paused(&self, thread: ThreadId) -> bool {
    self
      .model
      .threads()
      .get(&thread)
      .is_some_and(Thread::paused)
  }

  fn probe(&mut self, harness: Option<&HarnessName>, now: i64) -> Result {
    let probes = self
      .model
      .harnesses()
      .iter()
      .filter(|(name, _)| harness.is_none_or(|harness| harness == *name))
      .map(|(name, probe)| Event::HarnessProbed {
        harness: name.clone(),
        probe: probe.clone(),
      })
      .collect();

    self.record_all(probes, now)
  }

  pub(crate) fn progress(&mut self, clone: CloneId) -> bool {
    let now = unix_ms();

    let Some(data) = self.model.clones().get(&clone) else {
      return false;
    };

    let CloneState::Cloning { percent, stage } = data.state else {
      return false;
    };

    let root = data.root.clone();

    let next = Self::CLONE
      .iter()
      .position(|step| *step == (stage, percent))
      .map_or(0, |at| at + 1);

    let Some((stage, percent)) = Self::CLONE.get(next).copied() else {
      let finished = self.open(root, now).and_then(|project| {
        self.record(Event::CloneFinished { id: clone, project }, now)
      });

      self.report(finished);

      return false;
    };

    self.emit(
      Event::CloneProgressed {
        id: clone,
        percent,
        stage,
      },
      now,
    )
  }

  fn promote(&mut self, thread: ThreadId, now: i64) -> Result<Option<Wake>> {
    if self.active(thread).is_some() || self.paused(thread) {
      return Ok(None);
    }

    let next = self
      .model
      .queue(thread)
      .first()
      .map(|(id, run)| (*id, run.fresh, run.prompt.clone()));

    let Some((run, fresh, prompt)) = next else {
      return Ok(None);
    };

    let since = if fresh {
      Some(run)
    } else {
      self.model.since(thread)
    };

    let Some(harness) = self.model.thread(thread)?.harness.clone() else {
      return Ok(None);
    };

    let session = self.session(thread, harness, since, now)?;

    self.record(
      Event::RunCheckpointed {
        checkpoint: run.to_string(),
        id: run,
      },
      now,
    )?;

    self.record(
      Event::RunStarted {
        id: run,
        prompt,
        session,
      },
      now,
    )?;

    self.streams.insert(run, Transcript::default());

    Ok(self.next(run))
  }

  fn record(&mut self, event: Event, at: i64) -> Result {
    let at = Some(Timestamp::from(at));

    self.model.apply_at(&event, at)?;

    self.sequence += 1;

    self
      .outbox
      .send(Message::Notification(Notification::Event(Record {
        at,
        event,
        sequence: self.sequence,
      })));

    Ok(())
  }

  fn record_all(&mut self, events: Vec<Event>, at: i64) -> Result {
    let mut model = self.model.clone();

    for event in &events {
      model.apply(event)?;
    }

    for event in events {
      self.record(event, at)?;
    }

    Ok(())
  }

  fn refresh(&mut self, thread: ThreadId, now: i64) -> Result {
    let status = self
      .model
      .thread(thread)?
      .pull_request
      .as_ref()
      .and_then(|pull_request| pull_request.status)
      .filter(|status| status.checks.pending > 0);

    let Some(status) = status else {
      return Ok(());
    };

    self.record(
      Event::PullRequestChanged {
        status: PullRequestStatus {
          checks: Checks {
            failing: status.checks.failing,
            passing: status.checks.passing + status.checks.pending,
            pending: 0,
          },
          review: Some(ReviewDecision::Approved),
          state: status.state,
        },
        thread,
      },
      now,
    )
  }

  fn remove(&mut self, project: ProjectId, now: i64) -> Result {
    let threads = self
      .model
      .threads_of(project)
      .map(|(id, _)| id)
      .collect::<Vec<ThreadId>>();

    for thread in threads {
      self.delete(thread, now)?;
    }

    let automations = self
      .model
      .automations_of(project)
      .map(|(id, _)| id)
      .collect::<Vec<AutomationId>>();

    for id in automations {
      self.record(Event::AutomationDeleted { id }, now)?;
    }

    self.record(Event::ProjectRemoved { id: project }, now)
  }

  fn reopen(&mut self, thread: ThreadId, now: i64) -> Result {
    let Thread {
      base,
      branch,
      remote,
      ..
    } = self.model.thread(thread)?.clone();

    self.record(Event::ThreadReopened { id: thread }, now)?;

    self.record(
      Event::WorktreeAdded {
        base,
        branch,
        remote,
        thread,
      },
      now,
    )
  }

  fn report<T: Default>(&self, result: Result<T>) -> T {
    result.unwrap_or_else(|refusal| {
      self.outbox.send(Message::Error(refusal.to_string()));

      T::default()
    })
  }

  fn resolve(
    &mut self,
    approval: ApprovalId,
    response: ApprovalResponse,
    now: i64,
  ) -> Result<Option<Wake>> {
    let run = self
      .model
      .approvals()
      .get(&approval)
      .and_then(|approval| self.running(approval.session));

    let declined = match &response {
      ApprovalResponse::Answered { .. } => false,
      ApprovalResponse::Declined => true,
      ApprovalResponse::Selected { option } => option == script::REJECT,
    };

    self.record(
      Event::ApprovalResolved {
        id: approval,
        response,
      },
      now,
    )?;

    let Some(run) = run else {
      return Ok(None);
    };

    if declined {
      self.scripts.insert(run, script::declined());
    }

    Ok(Some(Wake { delay: PAUSE, run }))
  }

  fn resume(&mut self, thread: ThreadId, now: i64) -> Result<Option<Wake>> {
    self.record(Event::QueueResumed { thread }, now)?;

    self.promote(thread, now)
  }

  fn rewind(&mut self, files: bool, run: RunId, now: i64) -> Result {
    self.model.rewindable(run)?;

    if files {
      self.model.revertible(run)?;
    }

    let thread = self.model.run(run)?.thread;

    self.record(Event::ThreadRewound { run, thread }, now)?;

    if !files {
      return Ok(());
    }

    let mut diffs = Vec::new();

    for (id, _) in self.model.runs_of(thread).filter(|(_, run)| !run.rewound) {
      Self::merge(&mut diffs, self.turns.get(&id).cloned().unwrap_or_default());
    }

    let changed = Event::WorktreeChanged {
      files: diffs.iter().map(FileDiff::change).collect(),
      thread,
      uncommitted: !diffs.is_empty(),
    };

    self.committed.remove(&thread);

    self.diffs.insert(thread, diffs);

    self.record(changed, now)
  }

  fn run(
    &mut self,
    command: Command,
    now: i64,
  ) -> Result<(Response, Option<Wake>)> {
    let done = |()| (Response::Done, None);

    let wakes = |wake| (Response::Done, wake);

    match command {
      Command::ArchiveThread { .. }
      | Command::CancelClone { .. }
      | Command::CancelWorktree { .. }
      | Command::Configure { .. }
      | Command::DeleteAutomation { .. }
      | Command::MarkUnread { .. }
      | Command::MoveRun { .. }
      | Command::PinThread { .. }
      | Command::RenameThread { .. }
      | Command::SnoozeThread { .. }
      | Command::ViewThread { .. } => {
        let events = self.model.decide(&command)?.into_iter().collect();

        self.record_all(events, now).map(done)
      }
      Command::Branches { thread, .. } => Ok((self.branches(thread), None)),
      Command::Cancel { run } => self.cancel(run, now).map(wakes),
      Command::Cleanup => self
        .cleanup(now)
        .map(|cleanup| (Response::CleanupStarted { cleanup }, None)),
      Command::CloneProject { root, url } => self
        .start_clone(root, url, now)
        .map(|clone| (Response::CloneStarted { clone }, None)),
      Command::CloseThread { thread } => self.close(thread, now).map(done),
      Command::Commit {
        files,
        message,
        publish,
        thread,
        ..
      } => self.commit(files, message, publish, thread, now).map(done),
      Command::ConfigureSettings { changes } => {
        self.settings(changes, now).map(done)
      }
      Command::CreateAutomation { .. }
      | Command::CreateThread { .. }
      | Command::Delegate { .. }
      | Command::Harnesses
      | Command::Message { .. }
      | Command::ResumeLimited { .. }
      | Command::UpdateAutomation { .. } => {
        Err("not available in the demo".into())
      }
      Command::CreateBranch { branch, thread }
      | Command::SwitchBranch { branch, thread } => {
        self.switch(branch.to_string(), thread, now).map(done)
      }
      Command::CreateProject { root } | Command::OpenProject { root } => self
        .open(root, now)
        .map(|project| (Response::ProjectOpened { project }, None)),
      Command::DeleteThread { thread } => self.delete(thread, now).map(done),
      Command::Diff { options, thread } => {
        let files = self.diff_files(thread, options.scope);

        Ok((Response::Diff { files }, None))
      }
      Command::EditRun {
        attachments,
        run,
        text,
      } => self.edit(attachments, run, text.to_string(), now).map(done),
      Command::EndSession { session } => self.end(session, now).map(wakes),
      Command::Files { .. } => {
        let files = script::FILES.map(String::from).to_vec();

        Ok((Response::Files { files }, None))
      }
      Command::ForkThread { maker, run, thread } => self
        .fork(maker, run, thread, now)
        .map(|thread| (Response::ThreadCreated { thread }, None)),
      Command::Machine => {
        let machine = script::machine();

        Ok((Response::Machine { machine }, None))
      }
      Command::OpenAutomation { automation } => self
        .home(automation, now)
        .map(|thread| (Response::AutomationOpened { thread }, None)),
      Command::OpenScratch => self
        .scratch(now)
        .map(|project| (Response::ProjectOpened { project }, None)),
      Command::PauseAutomation { automation, paused } => {
        self.pause(automation, paused, now).map(done)
      }
      Command::Probe { harness } => self.probe(harness.as_ref(), now).map(done),
      Command::Pull { thread } => {
        self.sync(SyncKind::Pull, thread, now).map(done)
      }
      Command::Push { thread, .. } => {
        self.sync(SyncKind::Push, thread, now).map(done)
      }
      Command::ReadFile { path, .. } => {
        let text = script::file(&path);

        let response = Response::File {
          contents: FileContents::Text {
            text: text.into(),
            truncated: false,
          },
          size: u64::try_from(text.len()).unwrap_or_default(),
        };

        Ok((response, None))
      }
      Command::Refresh { thread } => self.refresh(thread, now).map(done),
      Command::RemoveProject { project, .. } => {
        self.remove(project, now).map(done)
      }
      Command::ReopenThread { thread } => self.reopen(thread, now).map(done),
      Command::Resolve { approval, response } => {
        self.resolve(approval, response, now).map(wakes)
      }
      Command::Resume { thread } => self.resume(thread, now).map(wakes),
      Command::Rewind { files, run } => self.rewind(files, run, now).map(done),
      Command::RunAutomation { automation } => self.trigger(automation, now),
      Command::Send {
        attachments,
        harness,
        mode,
        text,
        thread,
      } => {
        let prompt = Prompt {
          attachments,
          fresh: mode == SendMode::Fresh,
          text: text.to_string(),
        };

        self
          .send(
            harness.unwrap_or_else(HarnessName::default_harness),
            mode == SendMode::Steer,
            prompt,
            thread,
            now,
          )
          .map(|(run, wake)| (Response::RunQueued { run }, wake))
      }
      Command::SignIn { harness, .. } => self.sign_in(harness, now).map(done),
      Command::StartSideChat {
        attachments,
        text,
        thread,
      } => {
        let prompt = Prompt {
          attachments,
          fresh: false,
          text: text.to_string(),
        };

        self
          .start_side_chat(prompt, thread, now)
          .map(|(thread, wake)| (Response::ThreadCreated { thread }, wake))
      }
      Command::SteerRun { run } => self.steer(run, now).map(wakes),
      Command::Stop { run } => self.stop(run, now).map(wakes),
    }
  }

  fn running(&self, session: SessionId) -> Option<RunId> {
    self.model.session_run(session).map(|(id, _)| id)
  }

  fn schedule_thread(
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
          harness,
          project,
          prompt,
          schedule,
          title,
        },
        thread: Some(thread),
      },
      now,
    );
  }

  fn scratch(&mut self, now: i64) -> Result<ProjectId> {
    if let Some(id) = self.model.scratch() {
      return Ok(id);
    }

    let id = ProjectId::generate();

    self.record(
      Event::ScratchCreated {
        id,
        root: "/scratch".into(),
      },
      now,
    )?;

    Ok(id)
  }

  fn send(
    &mut self,
    harness: HarnessName,
    steer: bool,
    prompt: Prompt,
    thread: ThreadId,
    now: i64,
  ) -> Result<(RunId, Option<Wake>)> {
    let active = steer.then(|| self.active(thread)).flatten();

    if !self.model.thread(thread)?.is_open() {
      self.reopen(thread, now)?;
    }

    let (run, started) =
      self.start(thread, harness, prompt, Origin::User, steer, now)?;

    let promoted = match active {
      Some(active) => self.cancel(active, now)?,
      None => None,
    };

    let pending = self
      .model
      .pending(thread)
      .filter(|_| !steer)
      .map(|(approval, _)| approval)
      .collect::<Vec<ApprovalId>>();

    let declined = pending
      .into_iter()
      .map(|approval| self.resolve(approval, ApprovalResponse::Declined, now))
      .collect::<Result<Vec<Option<Wake>>>>()?
      .into_iter()
      .flatten()
      .last();

    Ok((run, promoted.or(declined).or(started)))
  }

  fn session(
    &mut self,
    thread: ThreadId,
    harness: HarnessName,
    since: Option<RunId>,
    now: i64,
  ) -> Result<SessionId> {
    let live = self
      .model
      .live_sessions(thread)
      .map(|(id, session)| (id, session.since))
      .next();

    if let Some((id, current)) = live {
      if current == since {
        return Ok(id);
      }

      self.record(Event::SessionEnded { id }, now)?;
    }

    let id = SessionId::generate();

    let options = script::options(&harness);

    self.record(
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness,
        id,
        native: None,
        since,
        thread,
      },
      now,
    )?;

    self.record(Event::SessionConfigured { id, options }, now)?;

    self.record(
      Event::SessionCommands {
        commands: script::commands(),
        id,
      },
      now,
    )?;

    Ok(id)
  }

  fn settings(
    &mut self,
    changes: Vec<mikage_protocol::Change>,
    now: i64,
  ) -> Result {
    let mut events = Vec::new();

    let mut harnesses = BTreeSet::new();

    for mut change in changes {
      if change.key.definition().kind == mikage_protocol::Kind::Secret
        && change.value.is_some()
      {
        change.value = Some(SettingValue::Bool(true));
      }

      if let SettingKey::Args { harness }
      | SettingKey::Base { harness }
      | SettingKey::Enabled { harness }
      | SettingKey::Env { harness, .. }
      | SettingKey::Program { harness }
      | SettingKey::Secret { harness, .. } = &change.key
      {
        harnesses.insert(harness.clone());
      }

      events.push(change.into());
    }

    self.record_all(events, now)?;

    let configured = self.model.settings().harnesses(&script::builtins());

    for harness in harnesses {
      let enabled = configured
        .iter()
        .find(|info| info.name == harness)
        .map(|info| info.enabled);

      let event = match enabled {
        None if !self.model.harnesses().contains_key(&harness) => continue,
        None => Event::HarnessRemoved { harness },
        Some(false) => Event::HarnessProbed {
          harness,
          probe: Probe::new(ProbeStatus::Disabled),
        },
        Some(true) => Event::HarnessProbed {
          probe: Probe {
            options: script::options(&harness),
            version: Some("1.0.0".into()),
            ..Probe::new(ProbeStatus::Ready)
          },
          harness,
        },
      };

      self.record(event, now)?;
    }

    Ok(())
  }

  fn settle(
    &mut self,
    run: RunId,
    now: i64,
    event: impl FnOnce(Transcript) -> Event,
  ) {
    self.scripts.remove(&run);

    let transcript = self.streams.remove(&run).unwrap_or_default();

    self.emit(event(transcript), now);

    self.summarized(run, now);
  }

  fn sign_in(&mut self, harness: HarnessName, now: i64) -> Result {
    let Some(probe) = self.model.harnesses().get(&harness).cloned() else {
      return Ok(());
    };

    self.record(
      Event::HarnessProbed {
        harness,
        probe: Probe {
          status: ProbeStatus::Ready,
          ..probe
        },
      },
      now,
    )
  }

  fn start(
    &mut self,
    thread: ThreadId,
    harness: HarnessName,
    prompt: Prompt,
    origin: Origin,
    steer: bool,
    now: i64,
  ) -> Result<(RunId, Option<Wake>)> {
    let Prompt {
      attachments,
      fresh,
      text,
    } = prompt;

    let current = self.model.thread(thread)?;

    let name = &self.model.project(current.project)?.name;

    let untitled = (current.title == PromptText::title(&text, &attachments)
      || current.side_chat() && current.title == Thread::SIDE_CHAT)
      && self.model.runs_of(thread).next().is_none();

    let script = if let Some(request) = AutomationDraft::request(&text) {
      script::setup(request)
    } else {
      let topic = script::Topic::of(name, &text);

      untitled
        .then(|| (TITLE_DELAY, Beat::Title(topic.title.into())))
        .into_iter()
        .chain(topic.turn())
        .collect()
    };

    self.session(thread, harness, self.model.since(thread), now)?;

    if self.paused(thread) {
      self.record(Event::QueueResumed { thread }, now)?;
    }

    let run = RunId::generate();

    self.record(
      Event::RunQueued {
        attachments,
        fresh,
        id: run,
        origin,
        prompt: text,
        steer,
        thread,
      },
      now,
    )?;

    self.scripts.insert(run, script);

    Ok((run, self.promote(thread, now)?))
  }

  fn start_clone(
    &mut self,
    root: Utf8PathBuf,
    url: CloneUrl,
    now: i64,
  ) -> Result<CloneId> {
    let remote = url
      .transport()
      .is_some_and(|transport| Transport::REMOTE.contains(&transport));

    if !remote {
      return Err(
        format!(
          "`{url}` cannot be cloned: only https, ssh and git URLs are allowed"
        )
        .into(),
      );
    }

    if self
      .model
      .projects()
      .values()
      .any(|project| project.root == root)
    {
      return Err(format!("`{root}` already exists and is not empty").into());
    }

    let id = CloneId::generate();

    self.record(Event::CloneStarted { id, root, url }, now)?;

    self.started = Some(id);

    Ok(id)
  }

  fn start_side_chat(
    &mut self,
    prompt: Prompt,
    source: ThreadId,
    now: i64,
  ) -> Result<(ThreadId, Option<Wake>)> {
    let current = self.model.thread(source)?.clone();

    let harness = current
      .harness
      .clone()
      .ok_or_else(|| format!("thread `{source}` has not started"))?;

    if !current.is_open() {
      self.reopen(source, now)?;
    }

    let id = ThreadId::generate();

    let title = PromptText::title(&prompt.text, &prompt.attachments);

    let asked = !title.is_empty();

    self.record_all(
      vec![
        Event::ThreadCreated {
          id,
          parent: Some(source),
          pending: false,
          project: current.project,
          title: if asked {
            title
          } else {
            Thread::SIDE_CHAT.into()
          },
          worktree: current.worktree,
        },
        Event::SideChatStarted { id },
      ],
      now,
    )?;

    if !asked {
      return Ok((id, None));
    }

    let (_, wake) = self.send(harness, false, prompt, id, now)?;

    Ok((id, wake))
  }

  fn steer(&mut self, run: RunId, now: i64) -> Result<Option<Wake>> {
    let thread = self.model.run(run)?.thread;

    self.record(Event::RunSteered { id: run }, now)?;

    match self.active(thread) {
      Some(active) => self.cancel(active, now),
      None if self.paused(thread) => self.resume(thread, now),
      None => self.promote(thread, now),
    }
  }

  pub(crate) fn step(&mut self, run: RunId) -> Option<Wake> {
    let (_, beat) = self.scripts.get_mut(&run)?.pop_front()?;

    let now = unix_ms();

    match beat {
      Beat::Ask(title) => {
        let session = self.model.runs().get(&run)?.session?;

        self.flush(run, now);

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
      } => self.schedule_thread(run, prompt, schedule, title, now),
      Beat::Complete => {
        let rest = self.scripts.remove(&run).unwrap_or_default();

        self.diff(run, now);

        self.settle(run, now, |transcript| Event::RunCompleted {
          id: run,
          stop_reason: StopReason::EndTurn,
          transcript,
        });

        if self.model.suggestible(run) {
          self.scripts.insert(run, rest);
        }
      }
      Beat::Suggest(prompt) => {
        if self.model.suggestible(run) {
          self.emit(Event::PromptSuggested { prompt, run }, now);
        }
      }
      Beat::Summary(summary) => self.summarize(run, summary),
      Beat::Title(title) => {
        let id = self.model.runs().get(&run)?.thread;

        self.emit(Event::ThreadTitled { id, title }, now);
      }
      Beat::Update(event) => self.update(run, event),
    }

    self.next(run)
  }

  fn stop(&mut self, run: RunId, now: i64) -> Result<Option<Wake>> {
    let thread = self.model.run(run)?.thread;

    if self.active(thread) != Some(run) {
      return Err(Self::idle(run).into());
    }

    if !self.model.queue(thread).is_empty() && !self.paused(thread) {
      self.record(Event::QueuePaused { thread }, now)?;
    }

    self.cancel(run, now)
  }

  pub(crate) fn summarize(&mut self, run: RunId, summary: String) {
    let Some(first) = self.streams.get(&run).and_then(|transcript| {
      transcript.groups().last().map(|group| group.start)
    }) else {
      return;
    };

    self
      .summaries
      .entry(run)
      .or_default()
      .push((first, summary));
  }

  pub(crate) fn summarized(&mut self, run: RunId, now: i64) {
    for (first, summary) in self.summaries.remove(&run).unwrap_or_default() {
      self.emit(
        Event::StepsSummarized {
          first,
          run,
          summary,
        },
        now,
      );
    }
  }

  fn switch(&mut self, branch: String, thread: ThreadId, now: i64) -> Result {
    self.model.switchable(thread)?;

    let Thread {
      branch: previous,
      remote,
      ..
    } = self.model.thread(thread)?.clone();

    self.record(
      Event::WorktreeBranched {
        branch: Some(branch.clone()),
        remote,
        thread,
      },
      now,
    )?;

    for branch in previous.into_iter().chain([branch]) {
      if !self.branches.contains(&branch) {
        self.branches.push(branch);
      }
    }

    self.record(
      Event::UpstreamChanged {
        thread,
        upstream: None,
      },
      now,
    )
  }

  fn sync(&mut self, sync: SyncKind, thread: ThreadId, now: i64) -> Result {
    match sync {
      SyncKind::Pull => self.model.pullable(thread)?,
      SyncKind::Push => {}
    }

    self.record_all(
      vec![
        Event::WorktreeSyncing { sync, thread },
        Event::UpstreamChanged {
          thread,
          upstream: Some(Upstream {
            ahead: 0,
            behind: 0,
          }),
        },
        Event::WorktreeSynced {
          commit: script::COMMIT.into(),
          pushed: true,
          thread,
        },
      ],
      now,
    )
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

  fn thread(
    &mut self,
    config: BTreeMap<String, String>,
    harness: &HarnessName,
    placement: Placement,
    project: ProjectId,
    title: String,
    now: i64,
  ) -> Result<ThreadId> {
    let id = ThreadId::generate();

    let main = script::BRANCHES[0];

    let (base, branch, worktree) = match placement {
      Placement::Checkout => (
        main.into(),
        main.into(),
        self.model.project(project)?.root.clone(),
      ),
      Placement::Worktree { base } => (
        base.unwrap_or_else(|| main.into()),
        self.named(project, &title, id),
        script::worktree(&id.to_string()),
      ),
    };

    let mut defaults = self.model.settings().config(Some(project), harness);

    defaults.extend(config);

    let created = Event::ThreadCreated {
      id,
      parent: None,
      pending: true,
      project,
      title,
      worktree,
    };

    let added = Event::WorktreeAdded {
      base: Some(base),
      branch: Some(branch),
      remote: Some(script::REMOTE.into()),
      thread: id,
    };

    let configured = defaults
      .into_iter()
      .map(|(option, value)| Event::ThreadConfigured { id, option, value });

    self.record_all(
      iter::once(created)
        .chain(configured)
        .chain([added])
        .collect(),
      now,
    )?;

    Ok(id)
  }

  fn trigger(
    &mut self,
    id: AutomationId,
    now: i64,
  ) -> Result<(Response, Option<Wake>)> {
    let automation = self.model.automation(id)?.clone();

    let next = automation
      .spec
      .schedule
      .next(Timestamp::from(now), &Utc)
      .filter(|_| !automation.paused());

    let thread = self.home(id, now)?;

    let (run, wake) = self.start(
      thread,
      automation.spec.harness,
      Prompt {
        text: automation.spec.prompt,
        ..Prompt::default()
      },
      Origin::Automation { automation: id },
      false,
      now,
    )?;

    self.record(
      Event::AutomationTriggered {
        id,
        next,
        run,
        thread,
      },
      now,
    )?;

    Ok((Response::AutomationTriggered { run, thread }, wake))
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

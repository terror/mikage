use super::*;

const PAUSE: u64 = 600;

const TITLE_DELAY: u64 = 900;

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

    self.promote(thread, unix_ms())
  }

  fn cancel(&mut self, run: RunId, now: i64) -> Option<Wake> {
    self.scripts.remove(&run);

    let data = self.model.runs().get(&run)?;

    let thread = data.thread;

    if data.state == RunState::Queued {
      self.emit(Event::RunCancelled { id: run }, now);
      return None;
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

  fn cleanup(&mut self, now: i64) {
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

    self.emit(
      Event::CleanupStarted {
        entries: Vec::new(),
        id,
        threads: threads.iter().map(|(thread, _)| *thread).collect(),
      },
      now,
    );

    for (thread, path) in threads {
      self.emit(
        Event::WorktreeCleaned {
          cleanup: id,
          entry: CleanupEntry {
            outcome: CleanupOutcome::Removed { bytes: 412_000_000 },
            path,
            thread,
          },
        },
        now,
      );
    }
  }

  fn clear(&mut self, thread: ThreadId, now: i64) {
    let queued = self
      .model
      .queue(thread)
      .into_iter()
      .map(|(run, _)| run)
      .collect::<Vec<RunId>>();

    for id in queued {
      self.emit(Event::RunCancelled { id }, now);
    }

    if let Some(run) = self.active(thread) {
      self.cancel(run, now);
    }

    let sessions = self
      .model
      .live_sessions(thread)
      .map(|(id, _)| id)
      .collect::<Vec<SessionId>>();

    for session in sessions {
      self.end(session, now);
    }
  }

  fn close(&mut self, thread: ThreadId, now: i64) {
    self.clear(thread, now);

    self.emit(Event::ThreadClosed { id: thread }, now);
  }

  fn commit(
    &mut self,
    files: Option<Vec<String>>,
    message: Option<String>,
    publish: Publish,
    thread: ThreadId,
    now: i64,
  ) -> Result<(), String> {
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

  fn configure(
    &mut self,
    option: String,
    thread: ThreadId,
    value: String,
    now: i64,
  ) {
    self.emit(
      Event::ThreadConfigured {
        id: thread,
        option,
        value,
      },
      now,
    );
  }

  fn create(&mut self, new: NewThread, now: i64) -> Option<Wake> {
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

    self.start(thread, harness, prompt, Origin::User, false, now)
  }

  fn delete(&mut self, thread: ThreadId, now: i64) {
    self.clear(thread, now);

    self.emit(Event::ThreadDeleted { id: thread }, now);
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
  ) {
    let name = self
      .model
      .runs()
      .get(&run)
      .and_then(|run| self.model.threads().get(&run.thread))
      .and_then(|thread| self.model.projects().get(&thread.project))
      .map_or_default(|project| project.name.clone());

    let script = script::turn(&name, &text);

    let edited = self.emit(
      Event::RunEdited {
        attachments,
        id: run,
        prompt: text,
      },
      now,
    );

    if edited {
      self.scripts.insert(run, script.into_iter().collect());
    }
  }

  pub(crate) fn emit(&mut self, event: Event, at: i64) -> bool {
    match self.record(event, at) {
      Ok(()) => true,
      Err(refusal) => {
        self.outbox.send(Message::Error(refusal));
        false
      }
    }
  }

  fn end(&mut self, session: SessionId, now: i64) -> Option<Wake> {
    let thread = self.model.sessions().get(&session)?.thread;

    if let Some(run) = self.running(session) {
      self.settle(run, now, |transcript| Event::RunFailed {
        id: run,
        message: "session ended".into(),
        transcript,
      });
    }

    self.emit(Event::SessionEnded { id: session }, now);

    self.promote(thread, now)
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
    run: Option<RunId>,
    thread: ThreadId,
    now: i64,
  ) -> Option<ThreadId> {
    let source = self.model.threads().get(&thread)?.clone();

    let run = run.or_else(|| self.model.forkable(thread))?;

    let id = ThreadId::generate();

    let title = format!("{} fork", source.title);

    let branch = self.named(source.project, &title, id);

    for event in [
      Event::ThreadCreated {
        id,
        parent: None,
        pending: true,
        project: source.project,
        worktree: script::worktree(&title),
        title,
      },
      Event::ThreadForked { id, run },
      Event::WorktreeAdded {
        base: source.base,
        branch: Some(branch),
        remote: source.remote,
        thread: id,
      },
    ] {
      if !self.emit(event, now) {
        return None;
      }
    }

    Some(id)
  }

  pub(crate) fn handle(&mut self, request: Request) -> Option<Wake> {
    let now = unix_ms();

    match request {
      Request::Command(command) => self.run(command, now),
      Request::Create(new) => self.create(new, now),
      Request::Scratch { select } => {
        self.scratch(select, now);
        None
      }
    }
  }

  fn home(&mut self, id: AutomationId, now: i64) -> Option<ThreadId> {
    let automation = self.model.automations().get(&id)?.clone();

    let live = self.model.home(&automation);

    if live.is_some() {
      return live;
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

    self.emit(Event::AutomationThreaded { id, thread }, now);

    Some(thread)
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

  fn open(&mut self, root: Utf8PathBuf, now: i64) -> Option<ProjectId> {
    let existing = self
      .model
      .projects()
      .iter()
      .find(|(_, project)| project.root == root)
      .map(|(id, _)| *id);

    if existing.is_some() {
      return existing;
    }

    let id = ProjectId::generate();

    let name = root.file_name().unwrap_or(root.as_str()).to_owned();

    self
      .emit(Event::ProjectCreated { id, name, root }, now)
      .then_some(id)
  }

  fn pause(&mut self, id: AutomationId, paused: bool, now: i64) {
    let Some(automation) = self.model.automations().get(&id) else {
      return;
    };

    let event = if paused {
      Event::AutomationPaused { id }
    } else {
      Event::AutomationResumed {
        id,
        next: automation.spec.schedule.next(Timestamp::from(now), &Utc),
      }
    };

    self.emit(event, now);
  }

  fn paused(&self, thread: ThreadId) -> bool {
    self
      .model
      .threads()
      .get(&thread)
      .is_some_and(Thread::paused)
  }

  fn pin(&mut self, pinned: bool, thread: ThreadId, now: i64) {
    let event = if pinned {
      Event::ThreadPinned { id: thread }
    } else {
      Event::ThreadUnpinned { id: thread }
    };

    self.emit(event, now);
  }

  fn probe(&mut self, harness: Option<&HarnessName>, now: i64) {
    let probes = self
      .model
      .harnesses()
      .iter()
      .filter(|(name, _)| harness.is_none_or(|harness| harness == *name))
      .map(|(name, probe)| (name.clone(), probe.clone()))
      .collect::<Vec<(HarnessName, Probe)>>();

    for (harness, probe) in probes {
      self.emit(Event::HarnessProbed { harness, probe }, now);
    }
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
      if let Some(project) = self.open(root, now) {
        self.emit(Event::CloneFinished { id: clone, project }, now);
      }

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

  fn promote(&mut self, thread: ThreadId, now: i64) -> Option<Wake> {
    if self.active(thread).is_some() || self.paused(thread) {
      return None;
    }

    let (run, fresh, prompt) = self
      .model
      .queue(thread)
      .first()
      .map(|(id, run)| (*id, run.fresh, run.prompt.clone()))?;

    let since = if fresh {
      Some(run)
    } else {
      self.model.since(thread)
    };

    let harness = self.model.threads().get(&thread)?.harness.clone()?;

    let session = self.session(thread, harness, since, now)?;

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

    self.next(run)
  }

  fn record(&mut self, event: Event, at: i64) -> Result<(), String> {
    let at = Some(Timestamp::from(at));

    self
      .model
      .apply_at(&event, at)
      .map_err(|error| error.to_string())?;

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

  fn refresh(&mut self, thread: ThreadId, now: i64) {
    let Some(status) = self
      .model
      .threads()
      .get(&thread)
      .and_then(|thread| thread.pull_request.as_ref()?.status)
      .filter(|status| status.checks.pending > 0)
    else {
      return;
    };

    self.emit(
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
    );
  }

  fn remove(&mut self, project: ProjectId, now: i64) {
    let threads = self
      .model
      .threads_of(project)
      .map(|(id, _)| id)
      .collect::<Vec<ThreadId>>();

    for thread in threads {
      self.delete(thread, now);
    }

    let automations = self
      .model
      .automations_of(project)
      .map(|(id, _)| id)
      .collect::<Vec<AutomationId>>();

    for id in automations {
      self.emit(Event::AutomationDeleted { id }, now);
    }

    self.emit(Event::ProjectRemoved { id: project }, now);
  }

  fn rename(&mut self, thread: ThreadId, title: String, now: i64) {
    self.emit(Event::ThreadRenamed { id: thread, title }, now);
  }

  fn reopen(&mut self, thread: ThreadId, now: i64) {
    let Some(Thread {
      base,
      branch,
      remote,
      state: ThreadState::Closed,
      ..
    }) = self.model.threads().get(&thread).cloned()
    else {
      return;
    };

    if self.emit(Event::ThreadReopened { id: thread }, now) {
      self.emit(
        Event::WorktreeAdded {
          base,
          branch,
          remote,
          thread,
        },
        now,
      );
    }
  }

  fn reply(&self, command: Command, response: Response) {
    self.outbox.send(Message::Reply {
      command,
      result: Ok(response),
    });
  }

  fn resolve(
    &mut self,
    approval: ApprovalId,
    response: ApprovalResponse,
    now: i64,
  ) -> Option<Wake> {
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

    Some(Wake { delay: PAUSE, run })
  }

  fn resume(&mut self, thread: ThreadId, now: i64) -> Option<Wake> {
    self.emit(Event::QueueResumed { thread }, now);

    self.promote(thread, now)
  }

  fn resume_limited(
    &mut self,
    thread: ThreadId,
    when: ResumeWhen,
    now: i64,
  ) -> Option<Wake> {
    let (_, limit) = self.model.limit(thread)?;

    match when {
      ResumeWhen::AtReset => {
        let at = limit.at()?;

        self.emit(Event::QueueResuming { at, thread }, now);

        None
      }
      ResumeWhen::Never if self.model.queue(thread).is_empty() => {
        self.resume(thread, now)
      }
      ResumeWhen::Never => {
        self.emit(Event::QueuePaused { thread }, now);

        None
      }
      ResumeWhen::Now => {
        let harness = self.model.threads().get(&thread)?.harness.clone()?;

        let prompt = Prompt {
          text: Continuation.render(),
          ..Prompt::default()
        };

        self.send(harness, true, prompt, thread, now)
      }
    }
  }

  fn rewind(&mut self, files: bool, run: RunId, now: i64) {
    let Some(thread) = self.model.runs().get(&run).map(|run| run.thread) else {
      return;
    };

    if !self.emit(Event::ThreadRewound { run, thread }, now) || !files {
      return;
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

    self.emit(changed, now);
  }

  fn run(&mut self, command: Command, now: i64) -> Option<Wake> {
    match command.clone() {
      Command::ArchiveThread { archived, thread } => {
        self.emit(
          if archived {
            Event::ThreadArchived { id: thread }
          } else {
            Event::ThreadUnarchived { id: thread }
          },
          now,
        );
      }
      Command::Branches { thread, .. } => {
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

        self.reply(
          command,
          Response::Branches {
            branches,
            current: branch.or_else(|| Some(default.clone())),
            default: Some(default.clone()),
            occupied: thread.map(|_| default).into_iter().collect(),
          },
        );
      }
      Command::Cancel { run } => return self.cancel(run, now),
      Command::Cleanup => self.cleanup(now),
      Command::CloseThread { thread } => self.close(thread, now),
      Command::Commit {
        files,
        message,
        publish,
        thread,
        ..
      } => {
        let result = self
          .commit(files, message, publish, thread, now)
          .map(|()| Response::Done);

        self.outbox.send(Message::Reply { command, result });
      }
      Command::Configure {
        option,
        thread,
        value,
      } => self.configure(option, thread, value, now),
      Command::ConfigureSettings { changes } => {
        self.settings(changes, now);
        self.reply(command, Response::Done);
      }
      Command::CreateBranch { branch, thread }
      | Command::SwitchBranch { branch, thread } => {
        self.switch(branch, thread, now);
        self.reply(command, Response::Done);
      }
      Command::CreateAutomation { .. }
      | Command::CreateThread { .. }
      | Command::Delegate { .. }
      | Command::Harnesses
      | Command::Message { .. }
      | Command::OpenScratch
      | Command::UpdateAutomation { .. } => {}
      Command::DeleteAutomation { automation } => {
        self.emit(Event::AutomationDeleted { id: automation }, now);
      }
      Command::DeleteThread { thread } => self.delete(thread, now),
      Command::Diff { options, thread } => {
        let files = self.diff_files(thread, options.scope);
        self.reply(command, Response::Diff { files });
      }
      Command::EditRun {
        attachments,
        run,
        text,
      } => self.edit(attachments, run, text.to_string(), now),
      Command::EndSession { session } => return self.end(session, now),
      Command::CancelClone { clone } => {
        self.emit(Event::CloneCancelled { id: clone }, now);
      }
      Command::CancelWorktree { thread } => {
        self.emit(Event::WorktreeCancelled { thread }, now);
      }
      Command::CloneProject { root, url } => {
        self.start_clone(command, root, url, now);
      }
      Command::Files { .. } => self.reply(
        command,
        Response::Files {
          files: script::FILES.map(String::from).to_vec(),
        },
      ),
      Command::ForkThread { run, thread } => {
        if let Some(thread) = self.fork(run, thread, now) {
          self.reply(command, Response::ThreadCreated { thread });
        }
      }
      Command::Machine => self.reply(
        command,
        Response::Machine {
          machine: script::machine(),
        },
      ),
      Command::MarkUnread { thread } => {
        self.emit(Event::ThreadUnread { id: thread }, now);
      }
      Command::MoveRun { before, run } => {
        self.emit(Event::RunMoved { before, id: run }, now);
      }
      Command::ReadFile { ref path, .. } => {
        let text = script::file(path);

        self.reply(
          command,
          Response::File {
            contents: FileContents::Text {
              text: text.into(),
              truncated: false,
            },
            size: u64::try_from(text.len()).unwrap_or_default(),
          },
        );
      }
      Command::OpenAutomation { automation } => {
        if let Some(thread) = self.home(automation, now) {
          self.reply(command, Response::AutomationOpened { thread });
        }
      }
      Command::CreateProject { root } | Command::OpenProject { root } => {
        if let Some(project) = self.open(root, now) {
          self.reply(command, Response::ProjectOpened { project });
        }
      }
      Command::PauseAutomation { automation, paused } => {
        self.pause(automation, paused, now);
      }
      Command::PinThread { pinned, thread } => self.pin(pinned, thread, now),
      Command::Probe { harness } => self.probe(harness.as_ref(), now),
      Command::Pull { thread } => self.sync(SyncKind::Pull, thread, now),
      Command::Push { thread, .. } => self.sync(SyncKind::Push, thread, now),
      Command::Refresh { thread } => self.refresh(thread, now),
      Command::RemoveProject { project, .. } => self.remove(project, now),
      Command::RenameThread { thread, title } => {
        self.rename(thread, title, now);
      }
      Command::ReopenThread { thread } => self.reopen(thread, now),
      Command::Resolve { approval, response } => {
        return self.resolve(approval, response, now);
      }
      Command::Resume { thread } => return self.resume(thread, now),
      Command::ResumeLimited { thread, when } => {
        return self.resume_limited(thread, when, now);
      }
      Command::Rewind { files, run } => self.rewind(files, run, now),
      Command::RunAutomation { automation } => {
        return self.trigger(automation, now);
      }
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

        return self.send(
          harness.unwrap_or_else(HarnessName::default_harness),
          mode == SendMode::Steer,
          prompt,
          thread,
          now,
        );
      }
      Command::SignIn { harness, .. } => self.sign_in(harness, now),
      Command::SnoozeThread { thread, until } => {
        self.emit(
          match until {
            Some(until) => Event::ThreadSnoozed { id: thread, until },
            None => Event::ThreadWoke { id: thread },
          },
          now,
        );
      }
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

        let (side, harness) = self.start_side_chat(&prompt, thread, now)?;

        self.reply(command, Response::ThreadCreated { thread: side });

        if !prompt.text.is_empty() || !prompt.attachments.is_empty() {
          return self.send(harness, false, prompt, side, now);
        }
      }
      Command::SteerRun { run } => return self.steer(run, now),
      Command::Stop { run } => return self.stop(run, now),
      Command::ViewThread { run, thread } => self.view(run, thread, now),
    }

    None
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

  fn scratch(&mut self, select: bool, now: i64) {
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

    if let Some(id) = id.filter(|_| select) {
      self.outbox.send(Message::Select(Selection::Project(id)));
    }
  }

  fn send(
    &mut self,
    harness: HarnessName,
    steer: bool,
    prompt: Prompt,
    thread: ThreadId,
    now: i64,
  ) -> Option<Wake> {
    let active = steer.then(|| self.active(thread)).flatten();

    self.reopen(thread, now);

    let started = self.start(thread, harness, prompt, Origin::User, steer, now);

    let promoted = active.and_then(|run| self.cancel(run, now));

    let pending = self
      .model
      .pending(thread)
      .filter(|_| !steer)
      .map(|(approval, _)| approval)
      .collect::<Vec<ApprovalId>>();

    let declined = pending
      .into_iter()
      .filter_map(|approval| {
        self.resolve(approval, ApprovalResponse::Declined, now)
      })
      .last();

    promoted.or(declined).or(started)
  }

  fn session(
    &mut self,
    thread: ThreadId,
    harness: HarnessName,
    since: Option<RunId>,
    now: i64,
  ) -> Option<SessionId> {
    let live = self
      .model
      .live_sessions(thread)
      .map(|(id, session)| (id, session.since))
      .next();

    if let Some((id, current)) = live {
      if current == since {
        return Some(id);
      }

      self.emit(Event::SessionEnded { id }, now);
    }

    let id = SessionId::generate();

    let options = script::options(&harness);

    let started = self.emit(
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness,
        id,
        native: None,
        since,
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

  fn settings(&mut self, changes: Vec<mikage_protocol::Change>, now: i64) {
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

      self.emit(change.into(), now);
    }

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

      self.emit(event, now);
    }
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

  fn sign_in(&mut self, harness: HarnessName, now: i64) {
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

  fn start(
    &mut self,
    thread: ThreadId,
    harness: HarnessName,
    prompt: Prompt,
    origin: Origin,
    steer: bool,
    now: i64,
  ) -> Option<Wake> {
    let Prompt {
      attachments,
      fresh,
      text,
    } = prompt;

    let project = self.model.threads().get(&thread)?.project;

    let name = &self.model.projects().get(&project)?.name;

    let current = self.model.threads().get(&thread)?;

    let untitled = (current.title == PromptText::title(&text, &attachments)
      || current.side_chat() && current.title == Thread::SIDE_CHAT)
      && self.model.runs_of(thread).next().is_none();

    let script = if let Some(request) = AutomationDraft::request(&text) {
      script::setup(request)
    } else {
      untitled
        .then(|| (TITLE_DELAY, Beat::Title(script::title(name, &text).into())))
        .into_iter()
        .chain(script::turn(name, &text))
        .collect()
    };

    self.session(thread, harness, self.model.since(thread), now)?;

    if self.paused(thread) {
      self.emit(Event::QueueResumed { thread }, now);
    }

    let run = RunId::generate();

    let queued = self.emit(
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
    );

    if !queued {
      return None;
    }

    self.scripts.insert(run, script);

    self.promote(thread, now)
  }

  fn start_clone(
    &mut self,
    command: Command,
    root: Utf8PathBuf,
    url: CloneUrl,
    now: i64,
  ) {
    let refusal = if !url
      .transport()
      .is_some_and(|transport| Transport::REMOTE.contains(&transport))
    {
      Some(format!(
        "`{url}` cannot be cloned: only https, ssh and git URLs are allowed"
      ))
    } else if self
      .model
      .projects()
      .values()
      .any(|project| project.root == root)
    {
      Some(format!("`{root}` already exists and is not empty"))
    } else {
      None
    };

    if let Some(refusal) = refusal {
      self.outbox.send(Message::Reply {
        command,
        result: Err(refusal),
      });

      return;
    }

    let clone = CloneId::generate();

    if self.emit(
      Event::CloneStarted {
        id: clone,
        root,
        url,
      },
      now,
    ) {
      self.reply(command, Response::CloneStarted { clone });
      self.started = Some(clone);
    }
  }

  fn start_side_chat(
    &mut self,
    prompt: &Prompt,
    source: ThreadId,
    now: i64,
  ) -> Option<(ThreadId, HarnessName)> {
    let current = self.model.threads().get(&source)?.clone();

    let harness = current.harness?;

    let id = ThreadId::generate();

    let title = PromptText::title(&prompt.text, &prompt.attachments);

    let events = [
      Event::ThreadCreated {
        id,
        parent: Some(source),
        pending: false,
        project: current.project,
        title: if title.is_empty() {
          Thread::SIDE_CHAT.into()
        } else {
          title
        },
        worktree: current.worktree,
      },
      Event::SideChatStarted { id },
    ];

    self.reopen(source, now);

    events
      .into_iter()
      .all(|event| self.emit(event, now))
      .then_some((id, harness))
  }

  fn steer(&mut self, run: RunId, now: i64) -> Option<Wake> {
    let thread = self.model.runs().get(&run)?.thread;

    if !self.emit(Event::RunSteered { id: run }, now) {
      return None;
    }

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

  fn stop(&mut self, run: RunId, now: i64) -> Option<Wake> {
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

  fn switch(&mut self, branch: String, thread: ThreadId, now: i64) {
    let Some((previous, remote)) = self
      .model
      .threads()
      .get(&thread)
      .map(|thread| (thread.branch.clone(), thread.remote.clone()))
    else {
      return;
    };

    for branch in previous.iter().chain([&branch]) {
      if !self.branches.contains(branch) {
        self.branches.push(branch.clone());
      }
    }

    self.emit(
      Event::WorktreeBranched {
        branch: Some(branch),
        remote,
        thread,
      },
      now,
    );

    self.emit(
      Event::UpstreamChanged {
        thread,
        upstream: None,
      },
      now,
    );
  }

  fn sync(&mut self, sync: SyncKind, thread: ThreadId, now: i64) {
    if !self.emit(Event::WorktreeSyncing { sync, thread }, now) {
      return;
    }

    self.emit(
      Event::UpstreamChanged {
        thread,
        upstream: Some(Upstream {
          ahead: 0,
          behind: 0,
        }),
      },
      now,
    );

    self.emit(
      Event::WorktreeSynced {
        commit: script::COMMIT.into(),
        pushed: true,
        thread,
      },
      now,
    );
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
  ) -> Option<ThreadId> {
    let thread = ThreadId::generate();

    let main = script::BRANCHES[0];

    let (base, branch, worktree) = match placement {
      Placement::Checkout => (
        main.into(),
        main.into(),
        self.model.projects().get(&project)?.root.clone(),
      ),
      Placement::Worktree { base } => (
        base.unwrap_or_else(|| main.into()),
        self.named(project, &title, thread),
        script::worktree(&title),
      ),
    };

    let created = self.emit(
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: true,
        project,
        title,
        worktree,
      },
      now,
    );

    if !created {
      return None;
    }

    let mut defaults = self.model.settings().config(Some(project), harness);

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
        base: Some(base),
        branch: Some(branch),
        remote: Some(script::REMOTE.into()),
        thread,
      },
      now,
    );

    Some(thread)
  }

  fn trigger(&mut self, id: AutomationId, now: i64) -> Option<Wake> {
    let automation = self.model.automations().get(&id)?.clone();

    let next = automation
      .spec
      .schedule
      .next(Timestamp::from(now), &Utc)
      .filter(|_| !automation.paused());

    let thread = self.home(id, now)?;

    self.outbox.send(Message::Select(Selection::Thread(thread)));

    let started = self.start(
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

    self.emit(
      Event::AutomationTriggered {
        id,
        next,
        run: started.run,
        thread,
      },
      now,
    );

    Some(started)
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

  fn view(&mut self, run: RunId, thread: ThreadId, now: i64) {
    self.emit(Event::ThreadViewed { run, thread }, now);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::SessionState};

  fn seeded() -> (Stage, mpsc::Receiver<Message>, ThreadId) {
    let (sender, receiver) = mpsc::channel();

    let mut stage = Stage::new(Outbox {
      sender,
      waker: None,
    });

    let (thread, live) = script::seed(&mut stage, 1_800_000_000_000);

    for run in live {
      while stage.step(run).is_some() {}
    }

    (stage, receiver, thread)
  }

  fn send(stage: &mut Stage, thread: ThreadId) -> Option<Wake> {
    stage.handle(Request::Command(Command::Send {
      attachments: Vec::new(),
      harness: Some(HarnessName::default_harness()),
      mode: SendMode::Queue,
      text: "foo".parse().unwrap(),
      thread,
    }))
  }

  #[test]
  fn close() {
    let (mut stage, _receiver, thread) = seeded();

    let run = send(&mut stage, thread).unwrap().run;

    while stage.step(run).is_some() {}

    stage.handle(Request::Command(Command::CloseThread { thread }));

    stage.model.check().unwrap();

    assert_eq!(
      stage.model.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::Cancelled,
      },
    );
  }

  #[test]
  fn harness_switch() {
    let (mut stage, _receiver, _) = seeded();

    let harness = "codex".parse::<HarnessName>().unwrap();

    for (value, expected) in [
      (Some(SettingValue::Bool(false)), ProbeStatus::Disabled),
      (None, ProbeStatus::Ready),
    ] {
      stage.handle(Request::Command(Command::ConfigureSettings {
        changes: vec![mikage_protocol::Change {
          key: SettingKey::Enabled {
            harness: harness.clone(),
          },
          scope: mikage_protocol::Scope::Global,
          value,
        }],
      }));

      assert_eq!(stage.model.harnesses()[&harness].status, expected);
    }
  }

  #[test]
  fn remove() {
    let (mut stage, _receiver, thread) = seeded();

    let run = send(&mut stage, thread).unwrap().run;

    send(&mut stage, thread);

    stage.handle(Request::Command(Command::Stop { run }));

    let project = stage.model.threads()[&thread].project;

    stage.handle(Request::Command(Command::RemoveProject {
      force: true,
      project,
    }));

    assert!(!stage.model.projects().contains_key(&project));
  }

  #[test]
  fn rewind() {
    let (mut stage, _receiver, thread) = seeded();

    let run = stage.model.runs_of(thread).next().unwrap().0;

    assert_ne!(stage.model.threads()[&thread].changes, []);

    stage.handle(Request::Command(Command::Rewind { files: true, run }));

    assert_eq!(stage.model.threads()[&thread].changes, []);

    assert_eq!(stage.diffs[&thread], []);
  }

  #[test]
  fn side_chat() {
    let (mut stage, _receiver, thread) = seeded();

    let runs = stage.model.runs_of(thread).count();

    let run = stage
      .handle(Request::Command(Command::StartSideChat {
        attachments: Vec::new(),
        text: "why redb?".parse().unwrap(),
        thread,
      }))
      .unwrap()
      .run;

    while stage.step(run).is_some() {}

    let run = &stage.model.runs()[&run];

    assert_eq!(
      run.state,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
    );

    let side = &stage.model.threads()[&run.thread];

    assert_eq!((side.side_chat(), side.parent), (true, Some(thread)));

    assert_eq!(stage.model.runs_of(thread).count(), runs);
  }

  #[test]
  fn script() {
    let (mut stage, receiver, thread) = seeded();

    let run = stage
      .handle(Request::Command(Command::Send {
        attachments: Vec::new(),
        harness: Some(HarnessName::default_harness()),
        mode: SendMode::Queue,
        text: "foo".parse().unwrap(),
        thread,
      }))
      .unwrap()
      .run;

    while stage.step(run).is_some() {}

    let session = stage.model.runs()[&run].session;

    let (approval, _) = stage
      .model
      .pending_approvals()
      .find(|(_, approval)| Some(approval.session) == session)
      .unwrap();

    stage.handle(Request::Command(Command::Resolve {
      approval,
      response: ApprovalResponse::Selected {
        option: "allow".into(),
      },
    }));

    while stage.step(run).is_some() {}

    assert_eq!(
      stage.model.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
    );

    assert_eq!(
      stage.model.runs()[&run].summaries,
      [(0, "Added a ⌘B sidebar shortcut".into())].into(),
    );

    assert_eq!(
      stage.model.suggestion(thread),
      Some((run, "Show ⌘B in the sidebar button's tooltip too")),
    );

    assert_eq!(
      stage.handle(Request::Command(Command::Commit {
        branch: None,
        files: None,
        message: None,
        publish: Publish::Push,
        thread,
      })),
      None,
    );

    assert_eq!(
      stage.model.threads()[&thread].commit,
      Some(CommitState::Committed {
        commit: script::COMMIT.into(),
        pushed: true,
      }),
    );

    let send = |stage: &mut Stage, mode: SendMode| {
      stage.handle(Request::Command(Command::Send {
        attachments: Vec::new(),
        harness: Some(HarnessName::default_harness()),
        mode,
        text: "foo".parse().unwrap(),
        thread,
      }))
    };

    let first = send(&mut stage, SendMode::Queue).unwrap().run;

    assert_eq!(send(&mut stage, SendMode::Queue), None);

    assert_eq!(send(&mut stage, SendMode::Queue), None);

    let waiting = |stage: &Stage| {
      stage
        .model
        .runs_of(thread)
        .filter(|(_, run)| run.state == RunState::Queued)
        .map(|(id, _)| id)
        .collect::<Vec<RunId>>()
    };

    let queued = waiting(&stage);

    stage.handle(Request::Command(Command::EditRun {
      attachments: Vec::new(),
      run: queued[1],
      text: "bar".parse().unwrap(),
    }));

    assert_eq!(stage.model.runs()[&queued[1]].prompt, "bar");

    stage.handle(Request::Command(Command::MoveRun {
      before: Some(queued[0]),
      run: queued[1],
    }));

    assert_eq!(waiting(&stage), [queued[1], queued[0]]);

    assert_eq!(
      stage.handle(Request::Command(Command::Cancel { run: queued[0] })),
      None
    );

    let steered = send(&mut stage, SendMode::Steer).unwrap().run;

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
      stage.handle(Request::Command(Command::Stop { run }));
      stage.paused(thread)
    };

    assert!(stopped(&mut stage, steered));

    assert_eq!(stage.model.runs()[&queued[1]].state, RunState::Queued);

    send(&mut stage, SendMode::Queue);

    assert!(!stage.paused(thread));

    let last = waiting(&stage)[0];

    assert!(stopped(&mut stage, queued[1]));

    stage.handle(Request::Command(Command::Resume { thread }));

    assert!(!stage.paused(thread));

    assert!(!stopped(&mut stage, last));

    let ended = send(&mut stage, SendMode::Queue).unwrap().run;

    let session = stage.model.runs()[&ended].session.unwrap();

    stage.handle(Request::Command(Command::EndSession { session }));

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

    let old = send(&mut stage, SendMode::Queue).unwrap().run;

    stopped(&mut stage, old);

    let fresh = send(&mut stage, SendMode::Fresh).unwrap().run;

    let [old, new] = [old, fresh].map(|run| {
      let session = stage.model.runs()[&run].session.unwrap();
      let session = &stage.model.sessions()[&session];
      (session.since, session.state)
    });

    assert_eq!(old, (None, SessionState::Ended));

    assert_eq!(new, (Some(fresh), SessionState::Running));

    send(&mut stage, SendMode::Queue);

    let promoted = waiting(&stage)[0];

    stage.handle(Request::Command(Command::SteerRun { run: promoted }));

    assert_eq!(stage.model.runs()[&promoted].state, RunState::Running);

    let mut mirror = State::new();

    for message in receiver.try_iter() {
      mirror.receive(message, 0);
    }

    assert_eq!(mirror.error, None);

    assert_eq!(mirror.model, stage.model);

    stage.model.check().unwrap();
  }
}

use super::*;

mod automations;
mod projects;
mod runs;
mod sessions;
mod tasks;
#[cfg(test)]
mod tests;
mod threads;

#[derive(Clone)]
pub struct Orchestrator(Arc<Inner>);

struct Inner {
  data: Utf8PathBuf,
  failed: watch::Sender<Option<Failure>>,
  harnesses: Arc<Harnesses>,
  lanes: Lanes,
  log: Arc<Log>,
  monitor: Monitor,
  publisher: Arc<Publisher>,
  rewinding: Mutex<HashMap<CommandId, oneshot::Sender<Result<(), String>>>>,
  sessions: Sessions,
  streams: Streams,
  timing: Timing,
  tools: OnceLock<Option<Arc<dyn ToolServer>>>,
  transports: OnceLock<&'static [Transport]>,
  waiting: Mutex<Vec<Waiter>>,
  worktrees: Arc<Worktrees>,
  writer: Writer,
}

impl Orchestrator {
  const DATABASE: &str = "mikage.redb";

  pub(crate) const LOGS: &str = "logs";

  const SERVE_LOG: &str = "serve.log";

  const SERVE_LOG_LIMIT: u64 = 10 << 20;

  pub(crate) fn decide(&self, command: &Command) -> Result {
    self
      .log()
      .commit(|state| Ok(Commit::new().events(state.decide(command)?)))
  }

  async fn dispatch(
    &self,
    command: CommandId,
    request: Command,
  ) -> Result<Response> {
    match request {
      Command::ArchiveThread { .. }
      | Command::CancelClone { .. }
      | Command::CancelWorktree { .. }
      | Command::DeleteAutomation { .. }
      | Command::MarkUnread { .. }
      | Command::MoveRun { .. }
      | Command::PinThread { .. }
      | Command::RenameThread { .. }
      | Command::SnoozeThread { .. }
      | Command::ViewThread { .. } => Self::done(self.decide(&request)),
      Command::Cancel { run } => Self::done(self.cancel(run).await),
      Command::Cleanup => Ok(Response::CleanupStarted {
        cleanup: self.0.worktrees.clean(command).await?,
      }),
      Command::CloneProject { root, url } => Ok(Response::CloneStarted {
        clone: self.clone_project(command, &root, url).await?,
      }),
      Command::CloseThread { thread } => {
        Self::done(self.close_thread(command, thread).await)
      }
      Command::Commit {
        branch,
        files,
        message,
        publish,
        thread,
      } => Self::done(self.publisher().commit_changes(
        command,
        thread,
        branch.as_ref(),
        files.as_deref(),
        message.as_deref(),
        publish,
      )),
      Command::Configure {
        option,
        thread,
        value,
      } => Self::done(self.configure(thread, option, value).await),
      Command::Branches {
        thread: Some(thread),
        ..
      } => {
        let worktree = self.log().thread(thread)?.worktree;

        let (branches, occupied) = Repository::heads(&worktree).await?;

        Ok(Response::Branches {
          branches,
          current: Repository::branch(&worktree).await?,
          default: Repository::open(&worktree).await?.trunk().await?,
          occupied,
        })
      }
      Command::Branches {
        project,
        thread: None,
      } => {
        let repository =
          Repository::open(&self.log().project(project)?.root).await?;

        let (branches, current) = repository.branches().await?;

        let named = self
          .log()
          .read()
          .threads()
          .values()
          .filter_map(|thread| thread.named.clone())
          .collect::<BTreeSet<String>>();

        Ok(Response::Branches {
          branches: branches
            .into_iter()
            .filter(|branch| !named.contains(branch))
            .collect(),
          current,
          default: repository.trunk().await?,
          occupied: Vec::new(),
        })
      }
      Command::ConfigureSettings { changes } => {
        Self::done(self.0.harnesses.configure(changes))
      }
      Command::CreateAutomation { spec, thread } => {
        Ok(Response::AutomationCreated {
          automation: self.create_automation(command, spec, thread)?,
        })
      }
      Command::CreateBranch { branch, thread } => {
        Self::done(self.publisher().switch_branch(thread, &branch, true).await)
      }
      Command::CreateProject { root } => Ok(Response::ProjectOpened {
        project: self.create_project(&root).await?,
      }),
      Command::CreateThread {
        placement,
        project,
        title,
      } => Ok(Response::ThreadCreated {
        thread: self
          .create_thread(command, project, &title, placement)
          .await?,
      }),
      Command::Delegate {
        harness,
        parent,
        prompt,
        title,
        workspace,
      } => self.delegate(
        command,
        Delegation {
          harness,
          parent,
          prompt,
          title,
          workspace,
        },
      ),
      Command::DeleteThread { thread } => {
        Self::done(self.delete_thread(command, thread).await)
      }
      Command::Diff { options, thread } => Ok(Response::Diff {
        files: self.0.worktrees.diff(thread, &options).await?,
      }),
      Command::EditRun {
        attachments,
        run,
        text,
      } => Self::done(self.edit_run(run, text.to_string(), attachments)),
      Command::EndSession { session } => {
        Self::done(self.end_session(session).await)
      }
      Command::Files { project, thread } => {
        let root = match thread {
          Some(thread) => self.log().thread(thread)?.worktree,
          None => self.log().project(project)?.root,
        };

        Ok(Response::Files {
          files: Repository::open(&root).await?.files().await?,
        })
      }
      Command::ForkThread { maker, run, thread } => {
        Ok(Response::ThreadCreated {
          thread: self.fork_thread(command, maker, thread, run).await?,
        })
      }
      Command::Harnesses => Ok(Response::Harnesses {
        harnesses: self.0.harnesses.builtins(),
      }),
      Command::Machine => Ok(Response::Machine {
        machine: self.0.monitor.sample(&self.0.data).await?,
      }),
      Command::Message {
        from,
        interrupt,
        text,
        thread,
      } => Ok(Response::RunQueued {
        run: self.message(command, from, thread, text, interrupt).await?,
      }),
      Command::OpenAutomation { automation } => {
        Ok(Response::AutomationOpened {
          thread: self.open_automation(command, automation)?,
        })
      }
      Command::OpenProject { root } => Ok(Response::ProjectOpened {
        project: self.open_project(&root).await?,
      }),
      Command::OpenScratch => Ok(Response::ProjectOpened {
        project: self.open_scratch().await?,
      }),
      Command::PauseAutomation { automation, paused } => {
        Self::done(self.pause_automation(automation, paused))
      }
      Command::Probe { harness } => {
        Self::done(self.0.harnesses.reprobe(harness.as_ref()))
      }
      Command::Pull { thread } => Self::done(self.publisher().sync_changes(
        command,
        thread,
        None,
        SyncKind::Pull,
      )),
      Command::Push { branch, thread } => Self::done(
        self
          .publisher()
          .sync_changes(command, thread, branch, SyncKind::Push),
      ),
      Command::ReadFile { path, thread } => {
        let worktree = self.log().thread(thread)?.worktree;

        let (contents, size) =
          path.parse::<WorktreePath>()?.read(worktree).await?;

        Ok(Response::File { contents, size })
      }
      Command::Refresh { thread } => {
        self.0.worktrees.refresh(thread).await?;
        self.publisher().sync_pull_request(thread).await;
        Ok(Response::Done)
      }
      Command::RemoveProject { force, project } => {
        Self::done(self.remove_project(command, project, force).await)
      }
      Command::ReopenThread { thread } => {
        Self::done(self.reopen_thread(command, thread))
      }
      Command::Resolve { approval, response } => {
        Self::done(self.resolve(approval, response).await)
      }
      Command::Resume { thread } => Self::done(self.resume(command, thread)),
      Command::ResumeLimited { thread, when } => {
        Self::done(self.resume_limited(command, thread, when))
      }
      Command::Rewind { files, run } => {
        Self::done(self.rewind(command, run, files).await)
      }
      Command::RunAutomation { automation } => {
        let (thread, run) = self.run_automation(command, automation)?;
        Ok(Response::AutomationTriggered { run, thread })
      }
      Command::Send {
        attachments,
        harness,
        mode,
        text,
        thread,
      } => Ok(Response::RunQueued {
        run: self
          .send(
            command,
            thread,
            self.harness_of(thread, harness)?,
            text.to_string(),
            attachments,
            mode,
          )
          .await?,
      }),
      Command::SignIn { harness, method } => {
        Self::done(self.0.harnesses.sign_in(&harness, &method))
      }
      Command::StartSideChat {
        attachments,
        text,
        thread,
      } => Ok(Response::ThreadCreated {
        thread: self.start_side_chat(
          command,
          thread,
          text.to_string(),
          attachments,
        )?,
      }),
      Command::SteerRun { run } => {
        Self::done(self.steer_run(command, run).await)
      }
      Command::Stop { run } => Self::done(self.stop(run).await),
      Command::SwitchBranch { branch, thread } => {
        Self::done(self.publisher().switch_branch(thread, &branch, false).await)
      }
      Command::UpdateAutomation { automation, spec } => {
        Self::done(self.update_automation(automation, spec))
      }
    }
  }

  fn done(result: Result) -> Result<Response> {
    result.map(|()| Response::Done)
  }

  async fn effect(&self, effect: &Effect) -> Result<Vec<Event>> {
    let thread = effect
      .thread()
      .and_then(|id| Some((id, self.log().thread(id).ok()?)));

    match (effect, thread) {
      (
        Effect::CleanWorktree {
          cleanup,
          path,
          thread,
        },
        _,
      ) => self.0.worktrees.clean_one(*cleanup, *thread, path).await,
      (Effect::Clone { clone }, _) => self.clone_repository(*clone).await,
      (
        Effect::DeleteWorktree {
          root,
          thread,
          worktree,
        },
        _,
      ) => {
        let repository = Repository::open(root).await?;

        self
          .0
          .worktrees
          .remove(&repository, *thread, worktree)
          .await?;

        Worktrees::forget(&repository, *thread).await?;

        Ok(Vec::new())
      }
      (_, None) => Ok(Vec::new()),
      (Effect::AddWorktree { request, .. }, Some((id, thread))) => {
        self.0.worktrees.prepare(id, &thread, request).await
      }
      (Effect::CloseThread { .. }, Some((id, _))) => {
        self.idle(id).await;

        let settle = {
          let state = self.log().read();

          state.thread(id).is_ok_and(Thread::is_open)
            && state.queue(id).is_empty()
        };

        if settle {
          self.close_thread(CommandId::generate(), id).await?;
        }

        Ok(Vec::new())
      }
      (
        Effect::Commit {
          branch,
          files,
          message,
          publish,
          ..
        },
        Some((id, thread)),
      ) => {
        let events = self
          .publisher()
          .commit_worktree(
            id,
            &thread,
            branch.as_deref(),
            files.as_deref(),
            message.as_deref(),
            *publish,
          )
          .await?;

        let left = self
          .0
          .worktrees
          .refresh(id)
          .await?
          .filter(|(_, _, snapshot)| snapshot.dirty)
          .map(|(worktree, ..)| worktree);

        let committed = events
          .iter()
          .any(|event| matches!(event, Event::WorktreeCommitted { .. }));

        let left = left.filter(|_| committed).map(|worktree| {
          self
            .log()
            .read()
            .threads()
            .iter()
            .filter(|(_, thread)| {
              thread.worktree == worktree && thread.is_open()
            })
            .map(|(id, thread)| Event::WorktreeChanged {
              files: thread.changes.clone(),
              thread: *id,
              uncommitted: true,
            })
            .collect::<Vec<Event>>()
        });

        Ok(
          events
            .into_iter()
            .chain(left.into_iter().flatten())
            .collect(),
        )
      }
      (Effect::Sync { branch, sync, .. }, Some((id, thread))) => {
        self
          .publisher()
          .sync_worktree(id, &thread.worktree, branch.as_deref(), *sync)
          .await
      }
      (Effect::RemoveWorktree { .. }, Some((id, thread))) => {
        let repository =
          Repository::open(&self.log().project(thread.project)?.root).await?;

        self
          .0
          .worktrees
          .remove(&repository, id, &thread.worktree)
          .await?;

        Ok(Vec::new())
      }
      (Effect::Rewind { checkpoint, .. }, Some((id, _))) => {
        for session in self.running_sessions(id) {
          self.end(session).await;
        }

        if let Some(checkpoint) = checkpoint {
          self.0.worktrees.ensure(id).await?;

          self.0.worktrees.restore(id, checkpoint).await?;

          self.0.worktrees.refresh(id).await?;
        }

        Ok(Vec::new())
      }
      (Effect::StartTurn { harness, .. }, Some((id, _))) => {
        Ok(self.start_turn(id, harness).await)
      }
      (Effect::Suggest { run, .. }, Some(_)) => {
        self.0.writer.suggest(*run).await
      }
      (Effect::Summarize { run, .. }, Some(_)) => {
        self.0.writer.summarize(*run).await.inspect_err(|error| {
          eprintln!(
            "error: failed to summarize run `{run}`: {}",
            ErrorChain(&error)
          );
        })
      }
      (Effect::Title { harness, run, .. }, Some((id, _))) => self
        .0
        .writer
        .title(id, harness, *run)
        .await
        .inspect_err(|error| {
          eprintln!(
            "error: failed to title thread `{id}`: {}",
            ErrorChain(&error)
          );
        }),
    }
  }

  pub async fn execute(
    &self,
    request: Option<CommandId>,
    command: Command,
  ) -> Result<Response> {
    let Some(request) = request else {
      return self.respond(CommandId::generate(), command).await;
    };

    if let Some(response) = self.log().receipt(request)? {
      return Ok(response);
    }

    let result = self.respond(request, command).await;

    if matches!(
      result,
      Err(Error::Storage {
        source: mikage_storage::Error::Duplicate { .. },
        ..
      })
    ) && let Some(response) = self.log().receipt(request)?
    {
      return Ok(response);
    }

    debug_assert!(result.is_err() || self.log().receipt(request)?.is_some());

    result
  }

  fn fail(&self, failure: Failure) {
    self.0.failed.send_if_modified(|failed| {
      let first = failed.is_none();
      failed.get_or_insert(failure);
      first
    });
  }

  pub async fn failed(&self) -> Failure {
    let failed = self
      .0
      .failed
      .subscribe()
      .wait_for(Option::is_some)
      .await
      .ok()
      .and_then(|failed| *failed);

    match failed {
      Some(failure) => failure,
      None => std::future::pending().await,
    }
  }

  async fn follow(self) {
    let mut interval = tokio::time::interval(self.0.timing.poll);

    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let mut seen = BTreeMap::new();

    loop {
      interval.tick().await;
      self.0.worktrees.follow(&mut seen).await;
    }
  }

  pub fn harness_infos(&self) -> Vec<HarnessInfo> {
    self.0.harnesses.infos(self.log().read().settings())
  }

  fn harness_of(
    &self,
    thread: ThreadId,
    harness: Option<HarnessName>,
  ) -> Result<HarnessName> {
    if let Some(harness) = harness {
      return Ok(harness);
    }

    let Thread {
      harness, project, ..
    } = self.log().thread(thread)?;

    Ok(
      harness
        .unwrap_or_else(|| self.log().read().settings().harness(Some(project))),
    )
  }

  fn keep(&self, task: impl Future<Output = ()> + Send + 'static) {
    let orchestrator = self.clone();

    let task = tokio::spawn(task);

    tokio::spawn(async move {
      task.await.ok();
      orchestrator.fail(Failure::Internal);
    });
  }

  pub fn keep_awake(
    &self,
    hold: impl Fn() -> io::Result<Process> + Send + 'static,
  ) {
    let mut state = self.state();

    let awake = |state: &State| {
      state.settings().keep_awake()
        && state
          .runs()
          .values()
          .any(|run| run.state == RunState::Running)
    };

    tokio::spawn(async move {
      while state.wait_for(awake).await.is_ok() {
        let process = hold().report("keep the computer awake");

        state.wait_for(|state| !awake(state)).await.ok();

        if let Some(mut process) = process {
          process.kill().await.ok();
        }
      }
    });
  }

  pub(crate) fn log(&self) -> &Arc<Log> {
    &self.0.log
  }

  pub fn open(
    data: &Utf8Path,
    driver: impl Driver,
    builtins: Vec<Harness>,
    timing: Timing,
  ) -> Result<Self> {
    let logs = data.join(Self::LOGS);

    std::fs::create_dir_all(&logs)
      .context(error::DataDirectory { path: &logs })?;

    let log = Arc::new(Log::open(&data.join(Self::DATABASE))?);

    let harnesses =
      Arc::new(Harnesses::load(data, builtins, driver, log.clone())?);

    let worktrees = Arc::new(Worktrees::new(data, log.clone(), timing));

    Ok(Self(Arc::new(Inner {
      data: data.into(),
      failed: watch::Sender::default(),
      harnesses: harnesses.clone(),
      lanes: Lanes::default(),
      log: log.clone(),
      monitor: Monitor::default(),
      publisher: Arc::new(Publisher::new(
        harnesses.clone(),
        log.clone(),
        timing,
        worktrees.clone(),
      )),
      rewinding: Mutex::default(),
      sessions: Sessions::default(),
      streams: Streams::new(log.clone()),
      timing,
      tools: OnceLock::new(),
      transports: OnceLock::new(),
      waiting: Mutex::default(),
      worktrees,
      writer: Writer::new(harnesses, log),
    })))
  }

  async fn perform(self, claim: Claim) {
    let effect = serde_json::from_str::<Effect>(&claim.effect);

    let _lane = match &effect {
      Ok(effect) => self.0.lanes.enter(effect.lane()).await,
      Err(_) => None,
    };

    let outcome = match &effect {
      Ok(effect) => {
        let (orchestrator, effect) = (self.clone(), effect.clone());

        tokio::spawn(async move { orchestrator.effect(&effect).await })
          .await
          .map_or_else(
            |_| Err("effect panicked".into()),
            |outcome| outcome.map_err(|error| ErrorChain(&error).to_string()),
          )
      }
      Err(error) => Err(ErrorChain(error).to_string()),
    };

    let retry = effect
      .as_ref()
      .is_ok_and(Effect::retryable)
      .then(|| self.0.timing.backoff(claim.attempts))
      .flatten();

    if (outcome.is_ok() || retry.is_none())
      && let Some(sender) =
        self.0.rewinding.lock().unwrap().remove(&claim.command)
    {
      sender.send(outcome.clone().map(|_| ())).ok();
    }

    let result = match (outcome, retry) {
      (Ok(events), _) => self.log().settle(events, &claim.id),
      (Err(error), Some(delay)) => self.log().retry(&claim, &error, delay),
      (Err(error), None) => {
        eprintln!("error: effect `{}` failed: {error}", claim.effect);

        self.log().settle(
          effect
            .ok()
            .and_then(|effect| effect.owes())
            .map_or_default(|owed| owed.failed(&error)),
          &claim.id,
        )
      }
    };

    result.report("settle effect");
  }

  pub fn probe(&self) {
    self.0.harnesses.watch();
  }

  pub(crate) fn publisher(&self) -> &Arc<Publisher> {
    &self.0.publisher
  }

  async fn react(self) {
    let mut state = self.state();

    let mut ended = self
      .log()
      .read()
      .runs()
      .iter()
      .filter(|(_, run)| !run.state.is_active())
      .map(|(id, _)| *id)
      .collect::<HashSet<RunId>>();

    loop {
      self.finish_tasks();

      self.refresh(&mut ended);

      if state.changed().await.is_err() {
        break;
      }
    }
  }

  fn refresh(&self, ended: &mut HashSet<RunId>) {
    let runs = self
      .log()
      .read()
      .runs()
      .iter()
      .filter(|(id, run)| !run.state.is_active() && ended.insert(**id))
      .map(|(id, run)| (*id, run.thread))
      .collect::<Vec<(RunId, ThreadId)>>();

    for (run, _) in &runs {
      self.0.writer.queue_summaries(*run);
      self.0.writer.queue_suggestion(*run);
    }

    let threads = runs
      .into_iter()
      .map(|(_, thread)| thread)
      .collect::<BTreeSet<ThreadId>>();

    for thread in threads {
      let orchestrator = self.clone();

      tokio::spawn(async move {
        orchestrator
          .0
          .worktrees
          .refresh(thread)
          .await
          .report(format_args!("diff thread `{thread}`"));
      });
    }
  }

  async fn respond(&self, id: CommandId, command: Command) -> Result<Response> {
    let answer = command.answer();

    let response = self.dispatch(id, command).await?;

    debug_assert_eq!(ResponseKind::from(&response), answer);

    Ok(response)
  }

  fn rotate(path: &Utf8Path, limit: u64) -> io::Result<bool> {
    let mut log =
      match std::fs::File::options().read(true).write(true).open(path) {
        Ok(log) => log,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
          return Ok(false);
        }
        Err(error) => return Err(error),
      };

    let len = log.metadata()?.len();

    if len <= limit {
      return Ok(false);
    }

    log.seek(SeekFrom::Start(len - limit))?;

    io::copy(&mut log, &mut std::fs::File::create(format!("{path}.1"))?)?;

    log.set_len(0)?;

    Ok(true)
  }

  pub fn serve(&self, tools: Option<Arc<dyn ToolServer>>) {
    assert!(self.0.tools.set(tools).is_ok(), "already serving");

    self.keep(self.clone().work());

    self.keep(self.clone().react());

    self.keep(self.clone().follow());

    self.keep(self.clone().schedule());

    self.keep(self.clone().sweep());

    self.keep(self.publisher().clone().sync_pull_requests());

    self.tidy(Timestamp::now());

    self.keep(self.clone().tidy_daily());
  }

  pub fn state(&self) -> watch::Receiver<State> {
    self.log().watch()
  }

  pub fn subscribe(&self, after: u64) -> Result<Subscription> {
    Ok(Subscription {
      setups: self.0.worktrees.tails(),
      ..self.0.streams.subscribe(after)?
    })
  }

  async fn sweep(self) {
    let mut interval = tokio::time::interval(self.0.timing.cleanup);

    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
      interval.tick().await;

      self.settle_inactive(Timestamp::now()).await;

      self
        .0
        .worktrees
        .cleanup(CommandId::generate(), false)
        .await
        .report("clean up worktrees");
    }
  }

  fn tidy(&self, now: Timestamp) {
    let old = OldLog::find(&self.log().read(), &self.0.data, now);

    for log in old.report("find old logs").into_iter().flatten() {
      std::fs::remove_file(&log.path)
        .report(format_args!("remove `{}`", log.path));
    }

    let path = self.0.data.join(Self::SERVE_LOG);

    Self::rotate(&path, Self::SERVE_LOG_LIMIT)
      .report(format_args!("rotate `{path}`"));
  }

  async fn tidy_daily(self) {
    let period = self.0.timing.logs;

    let mut interval =
      tokio::time::interval_at(tokio::time::Instant::now() + period, period);

    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
      interval.tick().await;

      self.tidy(Timestamp::now());
    }
  }

  async fn work(self) {
    loop {
      let claim = self.log().claim(self.0.timing.poll).await;

      let Some(claim) = claim.report("claim effect") else {
        self.fail(Failure::Database);
        break;
      };

      tokio::spawn(self.clone().perform(claim));
    }
  }
}

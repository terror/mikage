use super::*;

impl FromIterator<(ApprovalId, Approval)> for Approvals {
  fn from_iter<T: IntoIterator<Item = (ApprovalId, Approval)>>(
    approvals: T,
  ) -> Self {
    approvals
      .into_iter()
      .fold(Self::default(), |mut all, (id, approval)| {
        all.insert(id, approval);
        all
      })
  }
}

impl FromIterator<(RunId, Run)> for Runs {
  fn from_iter<T: IntoIterator<Item = (RunId, Run)>>(runs: T) -> Self {
    runs
      .into_iter()
      .fold(Self::default(), |mut all, (id, run)| {
        all.insert(id, run);
        all
      })
  }
}

#[derive(Clone, Copy)]
struct Ids {
  approval: ApprovalId,
  automation: AutomationId,
  project: ProjectId,
  run: RunId,
  session: SessionId,
  thread: ThreadId,
}

impl Ids {
  fn approval_requested(&self) -> Event {
    Event::ApprovalRequested {
      detail: ToolDetail {
        input: Some("foo".into()),
        kind: ToolKind::Execute,
        ..ToolDetail::default()
      },
      id: self.approval,
      input: false,
      options: vec![Self::option()],
      session: self.session,
      title: "baz".into(),
    }
  }

  fn approval_resolved(&self) -> Event {
    self.approval_selected("qux")
  }

  fn approval_selected(&self, option: &str) -> Event {
    Event::ApprovalResolved {
      id: self.approval,
      response: ApprovalResponse::Selected {
        option: option.into(),
      },
    }
  }

  fn automation_created(&self, thread: Option<ThreadId>) -> Event {
    Event::AutomationCreated {
      id: self.automation,
      next: Some(Timestamp::from(1)),
      spec: self.spec(),
      thread,
    }
  }

  fn config() -> ConfigOption {
    ConfigOption {
      category: None,
      current: "bar".into(),
      id: "foo".into(),
      name: "baz".into(),
      values: Vec::new(),
    }
  }

  fn item_updated(&self, index: usize, item: Item) -> Event {
    Event::ItemUpdated {
      index,
      item,
      run: self.run,
    }
  }

  fn new() -> Self {
    Self {
      approval: ApprovalId::generate(),
      automation: AutomationId::generate(),
      project: ProjectId::generate(),
      run: RunId::generate(),
      session: SessionId::generate(),
      thread: ThreadId::generate(),
    }
  }

  fn option() -> ApprovalOption {
    ApprovalOption {
      id: "qux".into(),
      kind: ApprovalOptionKind::AllowOnce,
      name: "quux".into(),
    }
  }

  fn project_created(&self) -> Event {
    Event::ProjectCreated {
      id: self.project,
      name: "foo".into(),
      root: "/foo".into(),
    }
  }

  fn run_cancelled(&self) -> Event {
    Event::RunCancelled { id: self.run }
  }

  fn run_completed(&self) -> Event {
    Event::RunCompleted {
      id: self.run,
      stop_reason: StopReason::EndTurn,
      transcript: vec![Item::Message { text: "bar".into() }].into(),
    }
  }

  fn run_failed(&self) -> Event {
    Event::RunFailed {
      id: self.run,
      message: "bar".into(),
      transcript: Transcript::default(),
    }
  }

  fn run_queued(&self) -> Event {
    Event::RunQueued {
      attachments: vec!["/foo".parse().unwrap()],
      id: self.run,
      origin: Origin::Agent {
        thread: self.thread,
      },
      prompt: "foo".into(),
      steer: false,
      thread: self.thread,
    }
  }

  fn run_started(&self) -> Event {
    Event::RunStarted {
      id: self.run,
      prompt: "foo".into(),
      session: self.session,
    }
  }

  fn session(&self, events: impl IntoIterator<Item = Event>) -> Vec<Event> {
    self.thread([self.session_started()].into_iter().chain(events))
  }

  fn session_ended(&self) -> Event {
    Event::SessionEnded { id: self.session }
  }

  fn session_started(&self) -> Event {
    Event::SessionStarted {
      capabilities: [Capability::Steer].into_iter().collect(),
      harness: "bar".parse().unwrap(),
      id: self.session,
      native: Some("foo".into()),
      thread: self.thread,
    }
  }

  fn spec(&self) -> AutomationSpec {
    AutomationSpec {
      config: BTreeMap::new(),
      harness: "foo".parse().unwrap(),
      project: self.project,
      prompt: "bar".into(),
      schedule: Schedule::Once {
        at: Timestamp::from(1),
      },
      title: "baz".into(),
    }
  }

  fn steps_summarized(&self, first: usize, summary: &str) -> Event {
    Event::StepsSummarized {
      first,
      run: self.run,
      summary: summary.into(),
    }
  }

  fn thread(&self, events: impl IntoIterator<Item = Event>) -> Vec<Event> {
    [self.project_created(), self.thread_created()]
      .into_iter()
      .chain(events)
      .collect()
  }

  fn thread_closed(&self) -> Event {
    Event::ThreadClosed { id: self.thread }
  }

  fn thread_created(&self) -> Event {
    Event::ThreadCreated {
      id: self.thread,
      parent: None,
      pending: false,
      project: self.project,
      title: "bar".into(),
      worktree: "/baz".into(),
    }
  }

  fn thread_pinned(&self) -> Event {
    Event::ThreadPinned { id: self.thread }
  }

  fn tool() -> Item {
    Item::ToolCall {
      detail: ToolDetail::default(),
      id: "foo".into(),
      status: ToolCallStatus::Completed,
      title: "bar".into(),
    }
  }

  fn usage_recorded(&self, at: i64) -> Event {
    Event::UsageRecorded {
      at: Timestamp::from(at),
      run: self.run,
      usage: Usage {
        context: None,
        cost: None,
        model: Some("foo".into()),
        tokens: Tokens {
          input: 1,
          ..Tokens::default()
        },
      },
    }
  }
}

#[test]
fn accessors() {
  let ids = Ids::new();

  let probe = Probe {
    account: None,
    auth: Vec::new(),
    message: None,
    options: Vec::new(),
    status: ProbeStatus::Ready,
    support: None,
    version: None,
  };

  let jobs = [Job {
    id: "foo".into(),
    kind: JobKind::Command,
    started: None,
    title: "bar".into(),
  }];

  let mut state = State::default();

  for event in [
    Event::HarnessProbed {
      harness: "foo".parse().unwrap(),
      probe: probe.clone(),
    },
    ids.project_created(),
    ids.thread_created(),
    ids.session_started(),
    ids.run_started(),
    ids.approval_requested(),
    Event::SessionJobs {
      id: ids.session,
      jobs: jobs.to_vec(),
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.approvals().keys().collect::<Vec<_>>(),
    [&ids.approval],
  );

  assert_eq!(state.harnesses(), &[("foo".parse().unwrap(), probe)].into(),);

  assert_eq!(state.jobs(ids.thread), Some((ids.session, jobs.as_slice())));

  assert_eq!(state.jobs(ThreadId::generate()), None);

  assert_eq!(state.projects().keys().collect::<Vec<_>>(), [&ids.project]);

  assert_eq!(state.sessions().keys().collect::<Vec<_>>(), [&ids.session]);
}

#[test]
fn apply() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.session([
    ids.run_started(),
    Event::ItemUpdated {
      index: 0,
      item: Item::Message { text: "foo".into() },
      run: ids.run,
    },
    ids.approval_requested(),
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state
      .pending_approvals()
      .map(|(id, _)| id)
      .collect::<Vec<_>>(),
    [ids.approval],
  );

  for event in [
    ids.approval_resolved(),
    ids.run_completed(),
    Event::SessionCommands {
      commands: vec![SlashCommand {
        description: "foo".into(),
        hint: Some("bar".into()),
        name: "baz".into(),
      }],
      id: ids.session,
    },
    Event::SessionConfigured {
      id: ids.session,
      options: vec![Ids::config()],
    },
    Event::SessionJobs {
      id: ids.session,
      jobs: vec![Job {
        id: "foo".into(),
        kind: JobKind::Command,
        started: None,
        title: "bar".into(),
      }],
    },
    Event::ThreadConfigured {
      id: ids.thread,
      option: "foo".into(),
      value: "bar".into(),
    },
    Event::ThreadRenamed {
      id: ids.thread,
      title: "qux".into(),
    },
    ids.thread_pinned(),
    Event::ThreadUnpinned { id: ids.thread },
    ids.session_ended(),
    ids.thread_closed(),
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
          detail: ToolDetail {
            input: Some("foo".into()),
            kind: ToolKind::Execute,
            ..ToolDetail::default()
          },
          index: 1,
          input: false,
          options: vec![Ids::option()],
          run: Some(ids.run),
          session: ids.session,
          state: ApprovalState::Resolved {
            response: ApprovalResponse::Selected {
              option: "qux".into(),
            },
          },
          title: "baz".into(),
        },
      )]
      .into_iter()
      .collect(),
      automations: BTreeMap::new(),
      cleanup: None,
      contexts: BTreeMap::new(),
      harnesses: BTreeMap::new(),
      projects: [(
        ids.project,
        Project {
          name: "foo".into(),
          root: "/foo".into(),
          scratch: false,
        },
      )]
      .into(),
      quotas: BTreeMap::new(),
      runs: [(
        ids.run,
        Run {
          attachments: Vec::new(),
          changes: Vec::new(),
          checkpoint: None,
          end: None,
          origin: Origin::User,
          prompt: "foo".into(),
          rewound: false,
          session: Some(ids.session),
          state: RunState::Completed {
            stop_reason: StopReason::EndTurn,
          },
          steer: false,
          summaries: BTreeMap::new(),
          thread: ids.thread,
          transcript: vec![Item::Message { text: "bar".into() }].into(),
        },
      )]
      .into_iter()
      .collect(),
      sessions: [(
        ids.session,
        Session {
          capabilities: [Capability::Steer].into_iter().collect(),
          commands: vec![SlashCommand {
            description: "foo".into(),
            hint: Some("bar".into()),
            name: "baz".into(),
          }],
          harness: "bar".parse().unwrap(),
          jobs: Vec::new(),
          native: Some("foo".into()),
          options: vec![Ids::config()],
          state: SessionState::Ended,
          thread: ids.thread,
        },
      )]
      .into(),
      settings: Settings::default(),
      tasks: BTreeMap::new(),
      threads: [(
        ids.thread,
        Thread {
          archived: false,
          base: None,
          branch: None,
          changes: Vec::new(),
          commit: None,
          config: [("foo".into(), "bar".into())].into(),
          fork: None,
          harness: Some("bar".parse().unwrap()),
          parent: None,
          project: ids.project,
          pull_request: None,
          remote: None,
          renamed: true,
          state: ThreadState::Closed,
          title: "qux".into(),
          uncommitted: false,
          viewed: None,
          worktree: "/baz".into(),
          worktree_state: WorktreeState::Ready,
        },
      )]
      .into(),
      usage: Vec::new(),
    },
  );
}

#[test]
fn approval_outside_run() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.session([
    ids.run_started(),
    ids.run_completed(),
    ids.approval_requested(),
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.approvals()[&ids.approval],
    Approval {
      detail: ToolDetail {
        input: Some("foo".into()),
        kind: ToolKind::Execute,
        ..ToolDetail::default()
      },
      index: 0,
      input: false,
      options: vec![Ids::option()],
      run: None,
      session: ids.session,
      state: ApprovalState::Pending,
      title: "baz".into(),
    },
  );
}

#[track_caller]
fn assert_rejected(events: &[Event], expected: &str) {
  let mut state = State::default();

  let (last, rest) = events.split_last().unwrap();

  for event in rest {
    state.apply(event).unwrap();
  }

  let before = state.clone();

  assert_eq!(state.apply(last).unwrap_err().to_string(), expected);

  assert_eq!(state, before);
}

#[test]
fn automation() {
  let ids = Ids::new();

  let id = ids.automation;

  let mut state = State::default();

  for event in
    ids.thread([ids.automation_created(None), Event::AutomationPaused { id }])
  {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.automations()[&id],
    Automation {
      runs: Vec::new(),
      skipped: None,
      spec: ids.spec(),
      state: AutomationState::Paused,
      thread: None,
    },
  );

  for event in [
    Event::AutomationResumed {
      id,
      next: Some(Timestamp::from(2)),
    },
    Event::AutomationSkipped {
      id,
      next: Some(Timestamp::from(3)),
      reason: "foo".into(),
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.automations()[&id],
    Automation {
      runs: Vec::new(),
      skipped: Some("foo".into()),
      spec: ids.spec(),
      state: AutomationState::Active {
        next: Some(Timestamp::from(3))
      },
      thread: None,
    },
  );

  for event in [
    Event::AutomationThreaded {
      id,
      thread: ids.thread,
    },
    ids.run_queued(),
    Event::AutomationTriggered {
      id,
      next: Some(Timestamp::from(4)),
      run: ids.run,
      thread: ids.thread,
    },
    Event::AutomationUpdated {
      id,
      next: Some(Timestamp::from(5)),
      spec: ids.spec(),
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.automations()[&id],
    Automation {
      runs: vec![ids.run],
      skipped: None,
      spec: ids.spec(),
      state: AutomationState::Active {
        next: Some(Timestamp::from(5))
      },
      thread: Some(ids.thread),
    },
  );

  state.apply(&Event::AutomationDeleted { id }).unwrap();

  assert!(state.automations().is_empty());
}

#[test]
fn endings() {
  #[track_caller]
  fn case(event: fn(&Ids) -> Event, run: &RunState, reason: &str) {
    let ids = Ids::new();

    let mut state = State::default();

    for event in
      ids.session([ids.run_started(), ids.approval_requested(), event(&ids)])
    {
      state.apply(&event).unwrap();
    }

    assert_eq!(state.runs()[&ids.run].state, *run);

    assert_eq!(
      state.approvals()[&ids.approval].state,
      ApprovalState::Expired {
        reason: reason.into(),
      },
    );

    state.check().unwrap();
  }

  case(
    Ids::run_completed,
    &RunState::Completed {
      stop_reason: StopReason::EndTurn,
    },
    "turn ended",
  );

  case(
    Ids::run_failed,
    &RunState::Failed {
      message: "bar".into(),
    },
    "bar",
  );

  case(
    Ids::session_ended,
    &RunState::Failed {
      message: "session ended".into(),
    },
    "session ended",
  );
}

#[test]
fn failed_run_keeps_transcript() {
  let ids = Ids::new();

  let transcript = Transcript::from(vec![Item::Message { text: "bar".into() }]);

  let mut state = State::default();

  for event in ids.session([
    ids.run_started(),
    Event::RunFailed {
      id: ids.run,
      message: "baz".into(),
      transcript: transcript.clone(),
    },
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.runs()[&ids.run].transcript, transcript);
}

#[test]
fn harnesses() {
  let mut state = State::default();

  let foo = "foo".parse::<HarnessName>().unwrap();

  let builtin = HarnessInfo {
    args: vec!["bar".into()],
    base: None,
    builtin: true,
    enabled: true,
    env: [("BAZ".into(), "qux".into())].into(),
    label: "Foo".into(),
    name: foo.clone(),
    program: "foo".into(),
    secrets: BTreeSet::new(),
  };

  assert_eq!(
    state.settings().harnesses(std::slice::from_ref(&builtin)),
    std::slice::from_ref(&builtin),
  );

  for (key, value) in [
    ("harness.foo.args", Some(r#"["baz"]"#)),
    ("harness.foo.enabled", Some("false")),
    ("harness.foo.env.QUX", Some("quux")),
    ("harness.foo.label", Some("Bar")),
    ("harness.foo.secret.BAZ", None),
    ("harness.bar.base", Some("foo")),
    ("harness.bar.label", Some("Bar")),
    ("harness.baz.base", Some("qux")),
    ("harness.qux.program", Some("quux")),
    ("harness.quux.env.FOO", Some("")),
  ] {
    let key = key.parse::<SettingKey>().unwrap();

    state
      .apply(&Event::SettingChanged {
        value: Some(
          value.map_or(SettingValue::Bool(true), |value| key.value(value)),
        ),
        key,
        scope: Scope::Global,
      })
      .unwrap();
  }

  assert_eq!(
    state.settings().harnesses(std::slice::from_ref(&builtin)),
    [
      HarnessInfo {
        base: Some(foo.clone()),
        builtin: false,
        label: "Bar".into(),
        name: "bar".parse().unwrap(),
        ..builtin.clone()
      },
      HarnessInfo::local("baz".parse().unwrap()),
      HarnessInfo {
        args: vec!["baz".into()],
        enabled: false,
        env: [("QUX".into(), "quux".into())].into(),
        label: "Bar".into(),
        secrets: ["BAZ".into()].into(),
        ..builtin
      },
      HarnessInfo {
        program: "quux".into(),
        ..HarnessInfo::local("qux".parse().unwrap())
      },
    ],
  );

  state
    .apply(&Event::HarnessProbed {
      harness: foo.clone(),
      probe: Probe::new(ProbeStatus::Ready),
    })
    .unwrap();

  state
    .apply(&Event::HarnessRemoved {
      harness: foo.clone(),
    })
    .unwrap();

  assert_eq!(state.harnesses(), &BTreeMap::new());

  let favorites = SettingKey::Favorites { harness: foo };

  assert_eq!(state.settings().list(&favorites), [] as [String; 0]);

  state
    .apply(&Event::SettingChanged {
      key: favorites.clone(),
      scope: Scope::Global,
      value: Some(vec!["bar".to_owned()].into()),
    })
    .unwrap();

  assert_eq!(state.settings().list(&favorites), ["bar"]);
}

#[test]
fn pause() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.thread([]) {
    state.apply(&event).unwrap();
  }

  for (event, paused) in [
    (Event::QueuePaused { thread: ids.thread }, true),
    (Event::QueueResumed { thread: ids.thread }, false),
    (Event::QueuePaused { thread: ids.thread }, true),
    (ids.thread_closed(), false),
    (Event::ThreadReopened { id: ids.thread }, false),
    (Event::QueueResumed { thread: ids.thread }, false),
  ] {
    state.apply(&event).unwrap();
    assert_eq!(state.threads()[&ids.thread].paused(), paused);
  }
}

#[test]
fn pin() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.thread([ids.thread_pinned()]) {
    state.apply(&event).unwrap();
  }

  assert!(state.threads()[&ids.thread].pinned());

  state.apply(&ids.thread_closed()).unwrap();

  assert!(!state.threads()[&ids.thread].pinned());
}

#[test]
fn reopen() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.thread([
    ids.thread_closed(),
    Event::ThreadReopened { id: ids.thread },
  ]) {
    state.apply(&event).unwrap();
  }

  let thread = &state.threads()[&ids.thread];

  assert_eq!(
    (thread.state, &thread.worktree_state),
    (ThreadState::Open(Open::default()), &WorktreeState::Adding),
  );
}

#[test]
fn delete() {
  let ids = Ids::new();

  let (child, other, task, work) = (
    ThreadId::generate(),
    ThreadId::generate(),
    TaskId::generate(),
    RunId::generate(),
  );

  let (inbound, inbound_run) = (TaskId::generate(), RunId::generate());

  let mut state = State::default();

  for event in ids.session([
    Event::ThreadCreated {
      id: child,
      parent: Some(ids.thread),
      pending: false,
      project: ids.project,
      title: "foo".into(),
      worktree: "/foo".into(),
    },
    Event::ThreadCreated {
      id: other,
      parent: None,
      pending: false,
      project: ids.project,
      title: "bar".into(),
      worktree: "/bar".into(),
    },
    ids.automation_created(Some(ids.thread)),
    ids.run_queued(),
    Event::AutomationTriggered {
      id: ids.automation,
      next: None,
      run: ids.run,
      thread: ids.thread,
    },
    ids.run_started(),
    ids.approval_requested(),
    Event::RunQueued {
      attachments: Vec::new(),
      id: RunId::generate(),
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread: other,
    },
    Event::RunQueued {
      attachments: Vec::new(),
      id: work,
      origin: Origin::Task { task },
      prompt: "foo".into(),
      steer: false,
      thread: child,
    },
    Event::TaskCreated {
      child,
      id: task,
      parent: ids.thread,
      parent_run: Some(ids.run),
      run: work,
      title: "foo".into(),
    },
    Event::RunQueued {
      attachments: Vec::new(),
      id: inbound_run,
      origin: Origin::Task { task: inbound },
      prompt: "foo".into(),
      steer: false,
      thread: ids.thread,
    },
    Event::TaskCreated {
      child: ids.thread,
      id: inbound,
      parent: other,
      parent_run: None,
      run: inbound_run,
      title: "foo".into(),
    },
    Event::RunCancelled { id: inbound_run },
  ]) {
    state
      .apply(&event)
      .unwrap_or_else(|error| panic!("{event:?}: {error}"));
  }

  let expected = {
    let mut expected = state.clone();
    expected.approvals = Approvals::default();
    expected.runs = state
      .runs()
      .iter()
      .filter(|(_, run)| run.thread != ids.thread)
      .map(|(id, run)| (*id, run.clone()))
      .collect();
    expected.sessions.clear();
    expected.tasks.clear();
    expected.threads.remove(&ids.thread);
    expected.threads.get_mut(&child).unwrap().parent = None;
    let automation = expected.automations.get_mut(&ids.automation).unwrap();
    automation.runs.clear();
    automation.thread = None;
    expected
  };

  for event in [
    ids.run_completed(),
    ids.session_ended(),
    Event::ThreadDeleted { id: ids.thread },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(state, expected);
}

#[test]
fn queue() {
  #[track_caller]
  fn case(events: &[fn(&Ids) -> Event], state: RunState, started: bool) {
    let ids = Ids::new();

    let mut actual = State::default();

    for event in [
      Ids::project_created,
      Ids::thread_created,
      Ids::session_started,
      Ids::run_queued,
    ]
    .iter()
    .chain(events)
    {
      actual.apply(&event(&ids)).unwrap();
    }

    assert_eq!(
      actual.runs()[&ids.run],
      Run {
        attachments: vec!["/foo".parse().unwrap()],
        changes: Vec::new(),
        checkpoint: None,
        end: None,
        origin: Origin::Agent { thread: ids.thread },
        prompt: "foo".into(),
        rewound: false,
        session: started.then_some(ids.session),
        state,
        steer: false,
        summaries: BTreeMap::new(),
        thread: ids.thread,
        transcript: Transcript::default(),
      },
    );
  }

  case(&[], RunState::Queued, false);

  case(&[Ids::run_cancelled], RunState::Cancelled, false);

  case(
    &[Ids::run_failed],
    RunState::Failed {
      message: "bar".into(),
    },
    false,
  );

  case(&[Ids::run_started], RunState::Running, true);

  case(
    &[Ids::run_started, Ids::run_failed],
    RunState::Failed {
      message: "bar".into(),
    },
    true,
  );
}

#[test]
fn remove_project() {
  let ids = Ids::new();

  let other = ProjectId::generate();

  let setting = |scope| Event::SettingChanged {
    key: SettingKey::Harness,
    scope,
    value: Some(SettingKey::Harness.value("foo")),
  };

  let kept = [
    Event::ProjectCreated {
      id: other,
      name: "bar".into(),
      root: "/bar".into(),
    },
    setting(Scope::Project(other)),
  ];

  let mut expected = State::default();

  for event in &kept {
    expected.apply(event).unwrap();
  }

  let mut state = State::default();

  for event in [ids.project_created()].into_iter().chain(kept).chain([
    setting(Scope::Project(ids.project)),
    Event::ProjectRemoved { id: ids.project },
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(state, expected);

  state.apply(&ids.project_created()).unwrap();
}

#[test]
fn rewind() {
  let earlier = RunId::generate();

  let ids = Ids::new();

  let later = Ids {
    run: RunId::generate(),
    ..ids
  };

  let elsewhere = Ids {
    run: RunId::generate(),
    session: SessionId::generate(),
    thread: ThreadId::generate(),
    ..ids
  };

  let mut state = State::default();

  for event in ids.session([
    Event::RunStarted {
      id: earlier,
      prompt: "foo".into(),
      session: ids.session,
    },
    Event::RunFailed {
      id: earlier,
      message: "bar".into(),
      transcript: Transcript::default(),
    },
    ids.run_queued(),
    Event::RunCheckpointed {
      checkpoint: "baz".into(),
      id: ids.run,
    },
    ids.run_started(),
    Event::RunDiffed {
      checkpoint: "qux".into(),
      files: vec![FileChange {
        additions: 1,
        deletions: 2,
        path: "foo".into(),
      }],
      id: ids.run,
    },
    ids.run_completed(),
    later.run_started(),
    later.run_completed(),
    elsewhere.thread_created(),
    elsewhere.session_started(),
    elsewhere.run_started(),
    elsewhere.run_completed(),
    Event::ThreadRewound {
      run: ids.run,
      thread: ids.thread,
    },
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.forkable(ids.thread), Some(earlier));

  assert_eq!(
    state.runs()[&ids.run],
    Run {
      attachments: vec!["/foo".parse().unwrap()],
      changes: vec![FileChange {
        additions: 1,
        deletions: 2,
        path: "foo".into(),
      }],
      checkpoint: Some("baz".into()),
      end: Some("qux".into()),
      origin: Origin::Agent { thread: ids.thread },
      prompt: "foo".into(),
      rewound: true,
      session: Some(ids.session),
      state: RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      steer: false,
      summaries: BTreeMap::new(),
      thread: ids.thread,
      transcript: vec![Item::Message { text: "bar".into() }].into(),
    },
  );

  assert_eq!(
    state
      .runs()
      .iter()
      .map(|(id, run)| (*id, run.rewound))
      .collect::<Vec<(RunId, bool)>>(),
    [
      (earlier, false),
      (ids.run, true),
      (later.run, true),
      (elsewhere.run, false),
    ],
  );

  assert_eq!(state.sessions()[&ids.session].native, None);

  assert_eq!(
    state.sessions()[&elsewhere.session].native,
    Some("foo".into()),
  );
}

#[test]
fn fork() {
  let ids = Ids::new();

  let [earlier, rewound, run, later] = [(); 4].map(|()| RunId::generate());

  let child = Ids {
    run: RunId::generate(),
    session: SessionId::generate(),
    thread: ThreadId::generate(),
    ..ids
  };

  let grandchild = ThreadId::generate();

  let finished = |ids: Ids, id: RunId| {
    [
      Event::RunStarted {
        id,
        prompt: "foo".into(),
        session: ids.session,
      },
      Event::RunCompleted {
        id,
        stop_reason: StopReason::EndTurn,
        transcript: Transcript::default(),
      },
    ]
  };

  let forked = |id: ThreadId, run: RunId| {
    [
      Event::ThreadCreated {
        id,
        parent: None,
        pending: false,
        project: ids.project,
        title: "foo".into(),
        worktree: "/foo".into(),
      },
      Event::ThreadForked { id, run },
    ]
  };

  let mut state = State::default();

  for event in ids.session(
    [Event::ThreadConfigured {
      id: ids.thread,
      option: "foo".into(),
      value: "bar".into(),
    }]
    .into_iter()
    .chain(finished(ids, earlier))
    .chain(finished(ids, rewound))
    .chain([Event::ThreadRewound {
      run: rewound,
      thread: ids.thread,
    }])
    .chain(finished(ids, run))
    .chain(finished(ids, later))
    .chain(forked(child.thread, run))
    .chain([child.session_started()])
    .chain(finished(child, child.run))
    .chain(forked(grandchild, child.run)),
  ) {
    state.apply(&event).unwrap();
  }

  let thread = &state.threads()[&child.thread];

  assert_eq!(
    thread.fork,
    Some(Fork {
      runs: vec![earlier, run],
      thread: ids.thread,
    }),
  );

  assert_eq!(thread.config, [("foo".into(), "bar".into())].into());

  assert_eq!(thread.harness, Some("bar".parse().unwrap()));

  let conversation = |state: &State, thread| {
    state
      .conversation(thread)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>()
  };

  assert_eq!(conversation(&state, grandchild), [earlier, run, child.run],);

  for event in [
    Event::ThreadRewound {
      run: earlier,
      thread: ids.thread,
    },
    ids.session_ended(),
    Event::ThreadDeleted { id: ids.thread },
  ] {
    state.apply(&event).unwrap();

    assert_eq!(conversation(&state, grandchild).last(), Some(&child.run));
  }

  assert_eq!(state.threads()[&child.thread].fork, None);

  assert_eq!(
    state.threads()[&grandchild].fork,
    Some(Fork {
      runs: vec![child.run],
      thread: child.thread,
    }),
  );
}

#[test]
fn spent() {
  let ids = Ids::new();

  let mut state = State::default();

  let used = |amount, currency: &str| Event::UsageRecorded {
    at: Timestamp::from(0),
    run: ids.run,
    usage: Usage {
      cost: Some(Cost {
        amount,
        currency: currency.into(),
      }),
      ..Usage::default()
    },
  };

  for event in ids.session([
    ids.run_started(),
    used(4.0, "bar"),
    used(1.0, "foo"),
    used(2.0, "foo"),
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.spent("qux"), None);

  let native = state.sessions()[&ids.session].native.clone().unwrap();

  assert_eq!(
    state.spent(&native),
    Some(Cost {
      amount: 3.0,
      currency: "foo".into(),
    }),
  );
}

#[test]
fn steer() {
  let ids = Ids::new();

  let (queued, steered) = (RunId::generate(), RunId::generate());

  let mut state = State::default();

  for event in ids.session([
    ids.run_queued(),
    ids.run_started(),
    Event::RunQueued {
      attachments: Vec::new(),
      id: queued,
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread: ids.thread,
    },
    Event::RunQueued {
      attachments: Vec::new(),
      id: steered,
      origin: Origin::User,
      prompt: "bar".into(),
      steer: true,
      thread: ids.thread,
    },
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state
      .queue(ids.thread)
      .into_iter()
      .map(|(id, run)| (id, run.steer))
      .collect::<Vec<(RunId, bool)>>(),
    [(steered, true), (queued, false)],
  );

  let started = |id| Event::RunStarted {
    id,
    prompt: "foo".into(),
    session: ids.session,
  };

  let completed = |id| Event::RunCompleted {
    id,
    stop_reason: StopReason::EndTurn,
    transcript: Transcript::default(),
  };

  let viewed = |run| Event::ThreadViewed {
    run,
    thread: ids.thread,
  };

  let rewound = |run| Event::ThreadRewound {
    run,
    thread: ids.thread,
  };

  for event in [
    ids.run_completed(),
    started(steered),
    completed(steered),
    viewed(steered),
    started(queued),
    completed(queued),
    viewed(ids.run),
  ] {
    state.apply(&event).unwrap();
  }

  let runs = |state: &State| {
    state
      .conversation(ids.thread)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>()
  };

  assert_eq!(runs(&state), [ids.run, steered, queued]);

  assert_eq!(state.threads()[&ids.thread].viewed, Some(steered));

  assert_eq!(state.unread(ids.thread), Some(queued));

  let mut later = state.clone();

  later.apply(&rewound(queued)).unwrap();

  assert_eq!(runs(&later), [ids.run, steered]);

  let fork = Ids {
    thread: ThreadId::generate(),
    ..ids
  };

  for event in [
    rewound(steered),
    rewound(queued),
    fork.thread_created(),
    Event::ThreadForked {
      id: fork.thread,
      run: queued,
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(runs(&state), [ids.run]);

  assert_eq!(
    state.threads()[&fork.thread].fork.as_ref().unwrap().runs,
    [ids.run],
  );
}

#[test]
fn steps_summarized() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.session([
    ids.run_started(),
    ids.item_updated(0, Ids::tool()),
    ids.item_updated(1, Item::Message { text: "foo".into() }),
    ids.item_updated(2, Ids::tool()),
    ids.steps_summarized(0, "foo"),
    Event::RunCompleted {
      id: ids.run,
      stop_reason: StopReason::EndTurn,
      transcript: Transcript::default(),
    },
    ids.steps_summarized(2, &"a".repeat(Run::SUMMARY_LEN)),
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.runs()[&ids.run].summaries,
    [(0, "foo".into()), (2, "a".repeat(60))].into(),
  );
}

#[test]
fn task() {
  let ids = Ids::new();

  let (child, task, wake) =
    (ThreadId::generate(), TaskId::generate(), RunId::generate());

  let (steered, later) = (RunId::generate(), RunId::generate());

  let mut state = State::default();

  for event in ids.thread([
    Event::ThreadCreated {
      id: child,
      parent: Some(ids.thread),
      pending: false,
      project: ids.project,
      title: "foo".into(),
      worktree: "/baz".into(),
    },
    Event::RunQueued {
      attachments: Vec::new(),
      id: ids.run,
      origin: Origin::Task { task },
      prompt: "foo".into(),
      steer: false,
      thread: child,
    },
    Event::TaskCreated {
      child,
      id: task,
      parent: ids.thread,
      parent_run: None,
      run: ids.run,
      title: "foo".into(),
    },
    Event::RunQueued {
      attachments: Vec::new(),
      id: steered,
      origin: Origin::User,
      prompt: "foo".into(),
      steer: true,
      thread: child,
    },
    Event::RunQueued {
      attachments: Vec::new(),
      id: later,
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread: child,
    },
    Event::TaskEnded {
      id: task,
      state: TaskOutcome::Completed {
        result: "bar".into(),
      },
      wake: Some(wake),
    },
    Event::TaskAcknowledged { id: task },
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.threads()[&child].parent, Some(ids.thread));

  assert_eq!(
    state.task_run(&state.tasks()[&task]).map(|(id, _)| id),
    Some(steered),
  );

  assert_eq!(
    state.tasks()[&task],
    Task {
      child,
      parent: ids.thread,
      parent_run: None,
      run: ids.run,
      state: TaskState::Ended {
        delivery: Delivery::Acknowledged,
        outcome: TaskOutcome::Completed {
          result: "bar".into(),
        },
      },
      title: "foo".into(),
    },
  );

  assert_eq!(
    state
      .apply(&Event::TaskEnded {
        id: task,
        state: TaskOutcome::Cancelled,
        wake: None,
      })
      .unwrap_err()
      .to_string(),
    format!("task `{task}` already ended"),
  );
}

#[test]
fn title() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.thread([Event::ThreadTitled {
    id: ids.thread,
    title: "foo".into(),
  }]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.threads()[&ids.thread].title, "foo");
}

#[test]
fn triage() {
  let ids = Ids::new();

  let mut state = State::default();

  let snoozed = Event::ThreadSnoozed {
    id: ids.thread,
    until: Timestamp::from(1),
  };

  for event in ids.thread([Event::ThreadArchived { id: ids.thread }]) {
    state.apply(&event).unwrap();
  }

  assert!(state.threads()[&ids.thread].archived);

  for event in [
    Event::ThreadUnarchived { id: ids.thread },
    snoozed.clone(),
    Event::ThreadSnoozed {
      id: ids.thread,
      until: Timestamp::from(2),
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert!(!state.threads()[&ids.thread].archived);

  assert_eq!(
    state.threads()[&ids.thread].snoozed(),
    Some(Timestamp::from(2))
  );

  state.apply(&Event::ThreadWoke { id: ids.thread }).unwrap();

  assert_eq!(state.threads()[&ids.thread].snoozed(), None);

  for event in [snoozed.clone(), ids.session_started(), ids.run_queued()] {
    state.apply(&event).unwrap();
  }

  assert!(state.threads()[&ids.thread].snoozed().is_some());

  for event in [ids.run_started(), ids.approval_requested()] {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.threads()[&ids.thread].snoozed(), None);

  for event in [
    snoozed,
    ids.approval_resolved(),
    ids.run_completed(),
    ids.session_ended(),
    ids.thread_closed(),
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.threads()[&ids.thread].snoozed(), None);
}

#[test]
fn unread() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.session([ids.run_started()]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.unread(ids.thread), None);

  state.apply(&ids.run_completed()).unwrap();

  assert_eq!(state.unread(ids.thread), Some(ids.run));

  let other = RunId::generate();

  assert_eq!(
    state
      .apply(&Event::ThreadViewed {
        run: other,
        thread: ids.thread,
      })
      .unwrap_err()
      .to_string(),
    format!("run `{other}` not found"),
  );

  state
    .apply(&Event::ThreadViewed {
      run: ids.run,
      thread: ids.thread,
    })
    .unwrap();

  assert_eq!(state.unread(ids.thread), None);
}

#[test]
fn quota() {
  let ids = Ids::new();

  let mut state = State::default();

  let quota = |used: f64| Quota {
    pools: vec![QuotaPool {
      description: None,
      id: "foo".into(),
      label: None,
      meters: vec![QuotaMeter {
        id: "bar".into(),
        label: None,
        remaining: None,
        resets: None,
        unit: None,
        used: Some(used),
        window: None,
      }],
      state: None,
    }],
  };

  for event in ids.session([
    Event::QuotaUpdated {
      at: Timestamp::from(1),
      quota: quota(1.0),
      session: ids.session,
    },
    Event::QuotaUpdated {
      at: Timestamp::from(2),
      quota: quota(2.0),
      session: ids.session,
    },
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.quotas(),
    &BTreeMap::from([(
      "bar".parse().unwrap(),
      QuotaEntry {
        at: Timestamp::from(2),
        quota: quota(2.0),
      },
    )]),
  );

  let session = SessionId::generate();

  assert_rejected(
    &[Event::QuotaUpdated {
      at: Timestamp::from(1),
      quota: quota(1.0),
      session,
    }],
    &format!("session `{session}` not found"),
  );
}

#[test]
fn usage() {
  let ids = Ids::new();

  let mut state = State::default();

  for event in ids.session([
    ids.run_started(),
    Event::UsageRecorded {
      at: Timestamp::from(0),
      run: ids.run,
      usage: Usage {
        context: Some(ContextWindow { size: 4, used: 2 }),
        ..Usage::default()
      },
    },
    ids.usage_recorded(3),
    ids.usage_recorded(1),
    ids.usage_recorded(2),
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.context(ids.thread),
    Some(ContextWindow { size: 4, used: 2 })
  );

  let entry = |at: i64| UsageEntry {
    at: Timestamp::from(at),
    harness: "bar".parse().unwrap(),
    run: ids.run,
    session: ids.session,
    usage: Usage {
      context: None,
      cost: None,
      model: Some("foo".into()),
      tokens: Tokens {
        input: 1,
        ..Tokens::default()
      },
    },
  };

  assert_eq!(state.usage()[1..], [entry(1), entry(2), entry(3)]);

  assert_eq!(
    state.usage_between(Timestamp::from(2), Timestamp::from(3)),
    [entry(2)],
  );

  for event in [
    ids.run_completed(),
    ids.session_ended(),
    Event::ThreadDeleted { id: ids.thread },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.context(ids.thread), None);

  assert_eq!(state.usage().len(), 4);

  assert_rejected(
    &ids.session([
      ids.run_started(),
      ids.run_completed(),
      ids.usage_recorded(1),
    ]),
    &format!("run `{}` already finished", ids.run),
  );
}

#[test]
fn worktree_changed() {
  let ids = Ids::new();

  let mut state = State::default();

  let files = vec![FileChange {
    additions: 1,
    deletions: 2,
    path: "foo".into(),
  }];

  for event in [
    ids.project_created(),
    Event::ThreadCreated {
      id: ids.thread,
      parent: None,
      pending: true,
      project: ids.project,
      title: "bar".into(),
      worktree: "/baz".into(),
    },
    Event::WorktreeAdded {
      base: Some("qux".into()),
      branch: Some("quux".into()),
      remote: Some("corge".into()),
      thread: ids.thread,
    },
    Event::WorktreeChanged {
      files: files.clone(),
      thread: ids.thread,
      uncommitted: true,
    },
  ] {
    state.apply(&event).unwrap();
  }

  let thread = &state.threads()[&ids.thread];

  assert_eq!(thread.base.as_deref(), Some("qux"));

  assert_eq!(thread.branch.as_deref(), Some("quux"));

  assert_eq!(thread.remote.as_deref(), Some("corge"));

  assert_eq!(thread.changes, files);

  assert!(thread.uncommitted);
}

#[test]
fn worktree() {
  #[track_caller]
  fn case(event: fn(ThreadId) -> Event, expected: &WorktreeState) {
    let ids = Ids::new();

    let mut state = State::default();

    for event in [
      ids.project_created(),
      Event::ThreadCreated {
        id: ids.thread,
        parent: None,
        pending: true,
        project: ids.project,
        title: "bar".into(),
        worktree: "/baz".into(),
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.threads()[&ids.thread].worktree_state,
      WorktreeState::Adding,
    );

    let event = event(ids.thread);

    state.apply(&event).unwrap();

    assert_eq!(state.threads()[&ids.thread].worktree_state, *expected);

    assert_eq!(
      state.apply(&event).unwrap_err().to_string(),
      format!("thread `{}` has no worktree being added", ids.thread),
    );
  }

  case(
    |thread| Event::WorktreeAdded {
      base: None,
      branch: None,
      remote: None,
      thread,
    },
    &WorktreeState::Ready,
  );

  case(
    |thread| Event::WorktreeFailed {
      message: "foo".into(),
      thread,
    },
    &WorktreeState::Failed {
      message: "foo".into(),
    },
  );

  let ids = Ids::new();

  let mut state = State::default();

  for event in [
    ids.project_created(),
    Event::ThreadCreated {
      id: ids.thread,
      parent: None,
      pending: true,
      project: ids.project,
      title: "bar".into(),
      worktree: "/baz".into(),
    },
    Event::WorktreeSetup {
      command: "foo".into(),
      thread: ids.thread,
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.threads()[&ids.thread].worktree_state,
    WorktreeState::Setup {
      command: Some("foo".into()),
    },
  );

  state
    .apply(&Event::WorktreeAdded {
      base: None,
      branch: None,
      remote: None,
      thread: ids.thread,
    })
    .unwrap();

  assert_eq!(
    state.threads()[&ids.thread].worktree_state,
    WorktreeState::Ready,
  );
}

#[test]
fn check() {
  #[track_caller]
  fn case(events: &[Event], expected: Option<&str>) {
    let mut state = State::default();

    for event in events {
      state.apply(event).unwrap();
    }

    assert_eq!(
      state
        .check()
        .err()
        .map(|error| error.to_string())
        .as_deref(),
      expected,
    );
  }

  let ids = Ids::new();

  let other = Ids {
    run: RunId::generate(),
    session: SessionId::generate(),
    ..ids
  };

  case(
    &ids.session([ids.run_started(), ids.approval_requested()]),
    None,
  );

  case(
    &ids.session([ids.approval_requested()]),
    Some(&format!(
      "approval `{}` is pending outside a running run",
      ids.approval,
    )),
  );

  case(
    &ids.session([
      other.session_started(),
      ids.run_started(),
      other.run_started(),
    ]),
    Some(&format!(
      "thread `{}` has more than one running run",
      ids.thread,
    )),
  );

  case(
    &ids.session([other.session_started()]),
    Some(&format!(
      "thread `{}` has more than one running session",
      ids.thread,
    )),
  );
}

#[test]
fn cleanup() {
  let ids = Ids::new();

  let cleanup = CleanupId::generate();

  let started = |id| Event::CleanupStarted {
    entries: Vec::new(),
    id,
    threads: vec![ids.thread],
  };

  let cleaned = |cleanup, thread| Event::WorktreeCleaned {
    cleanup,
    entry: CleanupEntry {
      outcome: CleanupOutcome::Removed { bytes: 1 },
      path: "/baz".into(),
      thread,
    },
  };

  let other = CleanupId::generate();

  assert_rejected(
    &ids.thread([started(cleanup), started(other)]),
    &format!("cleanup `{cleanup}` is still running"),
  );

  assert_rejected(
    &ids.thread([cleaned(other, ids.thread)]),
    &format!("cleanup `{other}` not found"),
  );

  let thread = ThreadId::generate();

  assert_rejected(
    &ids.thread([started(cleanup), cleaned(cleanup, thread)]),
    &format!("cleanup `{cleanup}` is not waiting on thread `{thread}`"),
  );

  let mut state = State::default();

  for event in ids.thread([started(cleanup), cleaned(cleanup, ids.thread)]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(state.cleanup().unwrap().summary(), "1 removed, 0 kept",);

  assert_eq!(
    state.threads()[&ids.thread].worktree_state,
    WorktreeState::Removed,
  );

  for event in [
    started(other),
    Event::WorktreeAdded {
      base: None,
      branch: None,
      remote: None,
      thread: ids.thread,
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.threads()[&ids.thread].worktree_state,
    WorktreeState::Ready,
  );
}

#[test]
fn commit() {
  let ids = Ids::new();

  let other = ThreadId::generate();

  let mut state = State::default();

  let committing = Event::WorktreeCommitting {
    message: None,
    publish: Publish::PullRequest,
    thread: ids.thread,
  };

  for event in ids.thread([
    Event::ThreadCreated {
      id: other,
      parent: Some(ids.thread),
      pending: false,
      project: ids.project,
      title: "qux".into(),
      worktree: "/baz".into(),
    },
    Event::WorktreeChanged {
      files: Vec::new(),
      thread: ids.thread,
      uncommitted: true,
    },
    Event::WorktreeChanged {
      files: Vec::new(),
      thread: other,
      uncommitted: true,
    },
    committing.clone(),
  ]) {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.threads()[&ids.thread].commit,
    Some(CommitState::Committing {
      phase: CommitPhase::Queued,
    }),
  );

  state
    .apply(&Event::WorktreeCommitPhase {
      phase: CommitPhase::Opening,
      thread: ids.thread,
    })
    .unwrap();

  assert_eq!(
    state.threads()[&ids.thread].commit,
    Some(CommitState::Committing {
      phase: CommitPhase::Opening,
    }),
  );

  let pull_request = PullRequest {
    number: 1,
    title: "foo".into(),
    url: "bar".into(),
  };

  for event in [
    Event::WorktreeCommitted {
      commit: "bar".into(),
      pushed: true,
      thread: ids.thread,
    },
    Event::PullRequestOpened {
      pull_request: pull_request.clone(),
      thread: ids.thread,
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert_eq!(
    state.threads()[&ids.thread].pull_request,
    Some(pull_request),
  );

  assert_eq!(
    state.threads()[&ids.thread].commit,
    Some(CommitState::Committed {
      commit: "bar".into(),
      pushed: true,
    }),
  );

  assert_eq!(
    state
      .threads()
      .values()
      .map(|thread| thread.uncommitted)
      .collect::<Vec<bool>>(),
    [false, false],
  );

  for event in [
    Event::WorktreeChanged {
      files: Vec::new(),
      thread: other,
      uncommitted: true,
    },
    committing,
    Event::WorktreeCommitFailed {
      commit: Some("qux".into()),
      message: "baz".into(),
      thread: ids.thread,
    },
  ] {
    state.apply(&event).unwrap();
  }

  assert!(!state.threads()[&other].uncommitted);

  assert_eq!(
    state.threads()[&ids.thread].commit,
    Some(CommitState::Failed {
      message: "baz".into(),
    }),
  );
}

#[test]
fn errors() {
  let ids = Ids::new();

  let Ids {
    approval,
    automation,
    project,
    run,
    session,
    thread,
  } = ids;

  let other = Ids {
    project: ProjectId::generate(),
    run: RunId::generate(),
    ..ids
  };

  assert_rejected(
    &[ids.project_created(), ids.project_created()],
    &format!("project `{project}` already exists"),
  );

  assert_rejected(
    &[ids.project_created(), other.project_created()],
    "project already exists at `/foo`",
  );

  assert_rejected(
    &[Event::ProjectRemoved { id: project }],
    &format!("project `{project}` not found"),
  );

  assert_rejected(
    &ids.thread([Event::ProjectRemoved { id: project }]),
    &format!("project `{project}` still has threads or automations"),
  );

  assert_rejected(
    &[
      ids.project_created(),
      ids.automation_created(None),
      Event::ProjectRemoved { id: project },
    ],
    &format!("project `{project}` still has threads or automations"),
  );

  assert_rejected(
    &[
      Event::ScratchCreated {
        id: ids.project,
        root: "/foo".into(),
      },
      Event::ScratchCreated {
        id: other.project,
        root: "/bar".into(),
      },
    ],
    &format!("scratch project `{project}` already exists"),
  );

  assert_rejected(
    &[ids.thread_created()],
    &format!("project `{project}` not found"),
  );

  assert_rejected(
    &[Event::SettingChanged {
      key: SettingKey::Harness,
      scope: Scope::Project(project),
      value: None,
    }],
    &format!("project `{project}` not found"),
  );

  assert_rejected(
    &[
      ids.project_created(),
      Event::SettingChanged {
        key: SettingKey::Reprobe,
        scope: Scope::Project(project),
        value: None,
      },
    ],
    &format!(
      "setting `harness.reprobe` cannot be set in scope `project:{project}`"
    ),
  );

  assert_rejected(
    &[Event::SettingChanged {
      key: SettingKey::Reprobe,
      scope: Scope::Global,
      value: Some("foo".into()),
    }],
    "setting `harness.reprobe` must be a whole number of minutes from 1, \
    not `foo`",
  );

  assert_rejected(
    &ids.session([ids.run_started(), ids.run_completed(), ids.run_started()]),
    &format!("run `{run}` already exists"),
  );

  assert_rejected(
    &ids.session([ids.run_started(), ids.run_completed(), ids.run_failed()]),
    &format!("run `{run}` already finished"),
  );

  assert_rejected(&[ids.run_completed()], &format!("run `{run}` not found"));

  assert_rejected(
    &ids.thread([ids.run_queued(), ids.run_queued()]),
    &format!("run `{run}` already exists"),
  );

  assert_rejected(
    &ids.thread([ids.run_queued(), ids.run_cancelled(), ids.run_cancelled()]),
    &format!("run `{run}` is not queued"),
  );

  assert_rejected(
    &ids.thread([ids.run_queued(), ids.run_cancelled(), ids.run_failed()]),
    &format!("run `{run}` already finished"),
  );

  let elsewhere = Ids {
    thread: ThreadId::generate(),
    ..ids
  };

  assert_rejected(
    &ids.session([
      elsewhere.thread_created(),
      elsewhere.run_queued(),
      ids.run_started(),
    ]),
    &format!(
      "session `{session}` does not belong to thread `{}`",
      elsewhere.thread,
    ),
  );

  assert_rejected(
    &ids.session([ids.run_started(), other.run_started()]),
    &format!("session `{session}` has a running run"),
  );

  assert_rejected(
    &ids.session([ids.approval_requested(), ids.approval_requested()]),
    &format!("approval `{approval}` already exists"),
  );

  assert_rejected(
    &[ids.approval_resolved()],
    &format!("approval `{approval}` not found"),
  );

  assert_rejected(
    &ids.session([ids.approval_requested(), ids.approval_selected("foo")]),
    &format!("approval `{approval}` has no option `foo`"),
  );

  assert_rejected(
    &ids.session([
      ids.approval_requested(),
      ids.approval_resolved(),
      ids.approval_resolved(),
    ]),
    &format!("approval `{approval}` already resolved"),
  );

  assert_rejected(
    &ids.session([
      ids.approval_requested(),
      Event::ApprovalExpired {
        id: ids.approval,
        reason: "foo".into(),
      },
      ids.approval_resolved(),
    ]),
    &format!("approval `{approval}` expired"),
  );

  assert_rejected(
    &[ids.approval_requested()],
    &format!("session `{session}` not found"),
  );

  assert_rejected(
    &ids.session([ids.session_ended(), ids.approval_requested()]),
    &format!("session `{session}` already ended"),
  );

  assert_rejected(
    &[ids.session_ended()],
    &format!("session `{session}` not found"),
  );

  assert_rejected(
    &ids.session([ids.session_ended(), ids.session_ended()]),
    &format!("session `{session}` already ended"),
  );

  assert_rejected(
    &ids.session([ids.session_started()]),
    &format!("session `{session}` already exists"),
  );

  assert_rejected(
    &[ids.session_started()],
    &format!("thread `{thread}` not found"),
  );

  assert_rejected(
    &ids.thread([ids.thread_closed(), ids.session_started()]),
    &format!("thread `{thread}` is closed"),
  );

  assert_rejected(
    &ids.thread([ids.thread_closed(), ids.thread_closed()]),
    &format!("thread `{thread}` is closed"),
  );

  assert_rejected(
    &ids.thread([Event::ThreadReopened { id: thread }]),
    &format!("thread `{thread}` is open"),
  );

  assert_rejected(
    &ids.session([ids.thread_closed()]),
    &format!("thread `{thread}` has running sessions"),
  );

  assert_rejected(
    &ids.thread([ids.thread_created()]),
    &format!("thread `{thread}` already exists"),
  );

  assert_rejected(
    &[Event::ThreadRenamed {
      id: thread,
      title: "foo".into(),
    }],
    &format!("thread `{thread}` not found"),
  );

  assert_rejected(
    &ids.thread([Event::ThreadRenamed {
      id: thread,
      title: " ".into(),
    }]),
    &format!("thread `{thread}` title is empty"),
  );

  assert_rejected(
    &ids.thread([
      Event::ThreadRenamed {
        id: thread,
        title: "foo".into(),
      },
      Event::ThreadTitled {
        id: thread,
        title: "bar".into(),
      },
    ]),
    &format!("thread `{thread}` was renamed"),
  );

  assert_rejected(
    &ids.thread([Event::ThreadTitled {
      id: thread,
      title: " ".into(),
    }]),
    &format!("thread `{thread}` title is empty"),
  );

  assert_rejected(
    &[Event::ThreadTitled {
      id: thread,
      title: "foo".into(),
    }],
    &format!("thread `{thread}` not found"),
  );

  assert_rejected(
    &ids.thread([ids.thread_closed(), ids.thread_pinned()]),
    &format!("thread `{thread}` is closed"),
  );

  assert_rejected(
    &ids.thread([ids.thread_pinned(), ids.thread_pinned()]),
    &format!("thread `{thread}` is already pinned"),
  );

  assert_rejected(
    &[Event::ThreadUnpinned { id: thread }],
    &format!("thread `{thread}` not found"),
  );

  assert_rejected(
    &ids.thread([
      Event::ThreadArchived { id: thread },
      Event::ThreadArchived { id: thread },
    ]),
    &format!("thread `{thread}` is already archived"),
  );

  assert_rejected(
    &ids.thread([ids.run_queued(), Event::ThreadArchived { id: thread }]),
    &format!("thread `{thread}` has a queued or running run"),
  );

  assert_rejected(
    &ids.thread([Event::ThreadUnarchived { id: thread }]),
    &format!("thread `{thread}` is not archived"),
  );

  assert_rejected(
    &ids.thread([
      ids.thread_closed(),
      Event::ThreadSnoozed {
        id: thread,
        until: Timestamp::from(1),
      },
    ]),
    &format!("thread `{thread}` is closed"),
  );

  assert_rejected(
    &ids.thread([Event::ThreadWoke { id: thread }]),
    &format!("thread `{thread}` is not snoozed"),
  );

  assert_rejected(
    &[Event::ThreadDeleted { id: thread }],
    &format!("thread `{thread}` not found"),
  );

  assert_rejected(
    &ids.session([Event::ThreadDeleted { id: thread }]),
    &format!("thread `{thread}` has running sessions"),
  );

  assert_rejected(
    &ids.thread([ids.run_queued(), Event::ThreadDeleted { id: thread }]),
    &format!("thread `{thread}` has a queued or running run"),
  );

  assert_rejected(
    &ids.thread([Event::ThreadUnpinned { id: thread }]),
    &format!("thread `{thread}` is not pinned"),
  );

  assert_rejected(
    &ids.thread([Event::QueuePaused { thread }, Event::QueuePaused { thread }]),
    &format!("thread `{thread}` queue is already paused"),
  );

  let rewound = Event::ThreadRewound { run, thread };

  assert_rejected(
    &ids.thread([
      elsewhere.thread_created(),
      elsewhere.run_queued(),
      elsewhere.run_cancelled(),
      rewound.clone(),
    ]),
    &format!("run `{run}` not found"),
  );

  assert_rejected(
    &ids.thread([ids.run_queued(), rewound.clone()]),
    &format!("thread `{thread}` has a queued or running run"),
  );

  assert_rejected(
    &ids.thread([
      ids.run_queued(),
      ids.run_cancelled(),
      ids.thread_closed(),
      rewound.clone(),
    ]),
    &format!("thread `{thread}` is closed"),
  );

  let forked = Event::ThreadForked {
    id: elsewhere.thread,
    run,
  };

  assert_rejected(
    &ids.thread([ids.run_queued(), elsewhere.thread_created(), forked.clone()]),
    &format!("run `{run}` is not finished"),
  );

  assert_rejected(
    &ids.thread([
      ids.run_queued(),
      ids.run_cancelled(),
      Event::ThreadForked { id: thread, run },
    ]),
    &format!("thread `{thread}` already has a conversation"),
  );

  assert_rejected(
    &ids.thread([
      ids.run_queued(),
      ids.run_cancelled(),
      elsewhere.thread_created(),
      forked.clone(),
      forked,
    ]),
    &format!("thread `{}` already has a conversation", elsewhere.thread),
  );

  assert_rejected(
    &ids.session([
      ids.run_started(),
      Event::RunCheckpointed {
        checkpoint: "foo".into(),
        id: run,
      },
    ]),
    &format!("run `{run}` is not queued"),
  );

  let diffed = Event::RunDiffed {
    checkpoint: "foo".into(),
    files: Vec::new(),
    id: run,
  };

  assert_rejected(
    &ids.session([ids.run_started(), diffed.clone()]),
    &format!("run `{run}` has no checkpoint"),
  );

  assert_rejected(
    &ids.session([
      ids.run_queued(),
      Event::RunCheckpointed {
        checkpoint: "foo".into(),
        id: run,
      },
      ids.run_started(),
      diffed.clone(),
      diffed,
    ]),
    &format!("run `{run}` already has an end checkpoint"),
  );

  let committing = Event::WorktreeCommitting {
    message: Some("foo".into()),
    publish: Publish::Commit,
    thread,
  };

  assert_rejected(
    &ids.thread([committing.clone(), committing.clone()]),
    &format!("thread `{thread}` already has a commit in progress"),
  );

  assert_rejected(
    &ids.thread([Event::WorktreeCommitFailed {
      commit: None,
      message: "bar".into(),
      thread,
    }]),
    &format!("thread `{thread}` has no commit in progress"),
  );

  assert_rejected(
    &[
      ids.project_created(),
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: true,
        project,
        title: "bar".into(),
        worktree: "/baz".into(),
      },
      committing,
    ],
    &format!("thread `{thread}` has no ready worktree"),
  );
  let elsewhere = Ids {
    project: ProjectId::generate(),
    thread: ThreadId::generate(),
    ..ids
  };

  let sibling = Ids {
    thread: ThreadId::generate(),
    ..ids
  };

  let empty = |title: &str, prompt: &str| Event::AutomationCreated {
    id: automation,
    next: None,
    spec: AutomationSpec {
      prompt: prompt.into(),
      title: title.into(),
      ..ids.spec()
    },
    thread: None,
  };

  for (events, expected) in [
    (
      vec![
        ids.project_created(),
        ids.automation_created(None),
        ids.automation_created(None),
      ],
      format!("automation `{automation}` already exists"),
    ),
    (
      vec![ids.project_created(), empty(" ", "bar")],
      format!("automation `{automation}` title is empty"),
    ),
    (
      vec![ids.project_created(), empty("foo", " ")],
      format!("automation `{automation}` prompt is empty"),
    ),
    (
      vec![ids.automation_created(None)],
      format!("project `{project}` not found"),
    ),
    (
      vec![ids.project_created(), ids.automation_created(Some(thread))],
      format!("thread `{thread}` not found"),
    ),
    (
      ids.thread([ids.thread_closed(), ids.automation_created(Some(thread))]),
      format!("thread `{thread}` is closed"),
    ),
    (
      vec![
        ids.project_created(),
        Event::ProjectCreated {
          id: elsewhere.project,
          name: "foo".into(),
          root: "/bar".into(),
        },
        elsewhere.thread_created(),
        ids.automation_created(Some(elsewhere.thread)),
      ],
      format!(
        "thread `{}` is not in project `{project}`",
        elsewhere.thread,
      ),
    ),
    (
      vec![Event::AutomationPaused { id: automation }],
      format!("automation `{automation}` not found"),
    ),
    (
      vec![
        ids.project_created(),
        ids.automation_created(None),
        Event::AutomationPaused { id: automation },
        Event::AutomationPaused { id: automation },
      ],
      format!("automation `{automation}` is already paused"),
    ),
    (
      vec![
        ids.project_created(),
        ids.automation_created(None),
        Event::AutomationResumed {
          id: automation,
          next: None,
        },
      ],
      format!("automation `{automation}` is not paused"),
    ),
    (
      ids.thread([
        sibling.thread_created(),
        ids.run_queued(),
        ids.automation_created(None),
        Event::AutomationTriggered {
          id: automation,
          next: None,
          run,
          thread: sibling.thread,
        },
      ]),
      format!("run `{run}` not found"),
    ),
    (
      ids.thread([
        ids.run_queued(),
        Event::AutomationTriggered {
          id: automation,
          next: None,
          run,
          thread,
        },
      ]),
      format!("automation `{automation}` not found"),
    ),
    (
      vec![
        ids.project_created(),
        Event::AutomationUpdated {
          id: automation,
          next: None,
          spec: ids.spec(),
        },
      ],
      format!("automation `{automation}` not found"),
    ),
    (
      vec![
        ids.project_created(),
        ids.automation_created(None),
        Event::AutomationThreaded {
          id: automation,
          thread,
        },
      ],
      format!("thread `{thread}` not found"),
    ),
    (
      vec![Event::AutomationDeleted { id: automation }],
      format!("automation `{automation}` not found"),
    ),
    (
      vec![ids.steps_summarized(0, "foo")],
      format!("run `{run}` not found"),
    ),
    (
      ids.session([
        ids.run_started(),
        ids.item_updated(0, Ids::tool()),
        ids.steps_summarized(0, "foo"),
      ]),
      format!("run `{run}` has no finished group of steps at item 0"),
    ),
    (
      ids.session([
        ids.run_started(),
        ids.item_updated(0, Ids::tool()),
        ids.item_updated(1, Ids::tool()),
        ids.item_updated(2, Item::Message { text: "foo".into() }),
        ids.steps_summarized(1, "foo"),
      ]),
      format!("run `{run}` has no finished group of steps at item 1"),
    ),
    (
      ids.session([ids.run_started(), ids.steps_summarized(0, " ")]),
      format!("summary of run `{run}` must have 1 to 60 characters"),
    ),
    (
      ids.session([
        ids.run_started(),
        ids.steps_summarized(0, &"a".repeat(Run::SUMMARY_LEN + 1)),
      ]),
      format!("summary of run `{run}` must have 1 to 60 characters"),
    ),
  ] {
    assert_rejected(&events, &expected);
  }
}

#[test]
fn settings() {
  #[track_caller]
  fn change(state: &mut State, scope: Scope, key: &SettingKey, value: &str) {
    state
      .apply(&Event::SettingChanged {
        key: key.clone(),
        scope,
        value: (!value.is_empty()).then(|| key.value(value)),
      })
      .unwrap();
  }

  fn resolved(
    entries: &[(&SettingKey, &str, Option<Scope>)],
  ) -> BTreeMap<SettingKey, Resolved> {
    entries
      .iter()
      .map(|(key, value, source)| {
        (
          (*key).clone(),
          Resolved {
            source: *source,
            value: key.value(value),
          },
        )
      })
      .collect()
  }

  let ids = Ids::new();

  let other = ProjectId::generate();

  let (global, project) = (Scope::Global, Scope::Project(ids.project));

  let (foo, bar) = (
    "foo".parse::<HarnessName>().unwrap(),
    "bar".parse::<HarnessName>().unwrap(),
  );

  let option = |harness: &HarnessName, option: &str| SettingKey::Option {
    harness: harness.clone(),
    option: option.into(),
  };

  let (harness, reprobe) = (SettingKey::Harness, SettingKey::Reprobe);

  let (summaries, titles) = (SettingKey::Summaries, SettingKey::Titles);

  let (merged, unchanged, keep) = (
    SettingKey::DeleteMerged,
    SettingKey::DeleteUnchanged,
    SettingKey::Keep,
  );

  let (foo_baz, foo_qux, bar_baz) = (
    option(&foo, "baz"),
    option(&foo, "qux"),
    option(&bar, "baz"),
  );

  let mut state = State::default();

  for event in [
    ids.project_created(),
    Event::ProjectCreated {
      id: other,
      name: "bar".into(),
      root: "/bar".into(),
    },
  ] {
    state.apply(&event).unwrap();
  }

  let settings = state.settings();

  assert_eq!(
    settings.harness(Some(ids.project)),
    "claude-code".parse().unwrap()
  );

  assert_eq!(settings.config(Some(ids.project), &foo), BTreeMap::new());

  assert_eq!(settings.reprobe(), Duration::from_mins(5));

  assert!(settings.summaries(Some(ids.project)));

  assert!(settings.titles(Some(ids.project)));

  assert_eq!(settings.text_harness(Some(ids.project)), None);

  assert_eq!(settings.text_model(Some(ids.project), &foo), None);

  assert_eq!(settings.resolve(project, &foo_baz), None);

  assert_eq!(
    settings.resolved(project),
    resolved(&[
      (&harness, "claude-code", None),
      (&reprobe, "5", None),
      (&summaries, "true", None),
      (&titles, "true", None),
      (&merged, "false", None),
      (&unchanged, "false", None),
      (&keep, "uncommitted", None),
    ]),
  );

  change(&mut state, global, &harness, "foo");

  change(&mut state, global, &foo_baz, "a");

  change(&mut state, global, &foo_qux, "b");

  change(&mut state, global, &bar_baz, "c");

  change(&mut state, project, &harness, "bar");

  change(&mut state, project, &foo_qux, "d");

  change(&mut state, global, &reprobe, "2");

  let settings = state.settings();

  assert_eq!(settings.harness(None), foo);

  assert_eq!(settings.harness(Some(ids.project)), bar);

  assert_eq!(settings.harness(Some(other)), foo);

  assert_eq!(
    settings.config(Some(ids.project), &foo),
    [("baz".into(), "a".into()), ("qux".into(), "d".into())].into(),
  );

  assert_eq!(
    settings.config(Some(other), &foo),
    [("baz".into(), "a".into()), ("qux".into(), "b".into())].into(),
  );

  assert_eq!(
    settings.config(Some(ids.project), &bar),
    [("baz".into(), "c".into())].into(),
  );

  assert_eq!(settings.reprobe(), Duration::from_mins(2));

  assert_eq!(settings.get(project, &harness), Some(&"bar".into()));

  assert_eq!(settings.get(project, &reprobe), None);

  assert_eq!(
    settings.resolved(project),
    resolved(&[
      (&harness, "bar", Some(project)),
      (&bar_baz, "c", Some(global)),
      (&foo_baz, "a", Some(global)),
      (&foo_qux, "d", Some(project)),
      (&reprobe, "2", Some(global)),
      (&summaries, "true", None),
      (&titles, "true", None),
      (&merged, "false", None),
      (&unchanged, "false", None),
      (&keep, "uncommitted", None),
    ]),
  );

  change(&mut state, project, &harness, "");

  change(&mut state, project, &foo_qux, "");

  change(&mut state, global, &bar_baz, "");

  change(&mut state, global, &reprobe, "");

  assert_eq!(
    state.settings().resolved(project),
    resolved(&[
      (&harness, "foo", Some(global)),
      (&foo_baz, "a", Some(global)),
      (&foo_qux, "b", Some(global)),
      (&reprobe, "5", None),
      (&summaries, "true", None),
      (&titles, "true", None),
      (&merged, "false", None),
      (&unchanged, "false", None),
      (&keep, "uncommitted", None),
    ]),
  );

  let text_model = SettingKey::TextModel {
    harness: foo.clone(),
  };

  change(&mut state, global, &titles, "false");

  change(&mut state, project, &summaries, "false");

  change(&mut state, project, &SettingKey::TextHarness, "foo");

  change(&mut state, project, &text_model, "baz");

  let settings = state.settings();

  assert!(!settings.titles(Some(ids.project)));

  assert!(!settings.summaries(Some(ids.project)));

  assert!(settings.summaries(None));

  assert_eq!(settings.text_harness(None), None);

  assert_eq!(settings.text_harness(Some(ids.project)), Some(foo.clone()));

  assert_eq!(settings.text_model(None, &foo), None);

  assert_eq!(
    settings.text_model(Some(ids.project), &foo),
    Some("baz".into()),
  );

  assert_eq!(settings.text_model(Some(ids.project), &bar), None);
}

#[test]
fn rules() {
  #[track_caller]
  fn case(changes: &[(Scope, SettingKey, &str)], expected: Option<Rules>) {
    let ids = Ids::new();

    let mut state = State::default();

    state.apply(&ids.project_created()).unwrap();

    for (scope, key, value) in changes {
      let scope = match scope {
        Scope::Global => Scope::Global,
        Scope::Project(_) => Scope::Project(ids.project),
      };

      state
        .apply(&Event::SettingChanged {
          key: key.clone(),
          scope,
          value: Some(key.value(value)),
        })
        .unwrap();
    }

    assert_eq!(state.settings().rules(Some(ids.project)), expected);
  }

  let project = Scope::Project(ProjectId::generate());

  let rules = Rules {
    inactive: None,
    keep: Keep::Uncommitted,
    merged: true,
    unchanged: false,
  };

  case(&[], None);
  case(
    &[(Scope::Global, SettingKey::DeleteMerged, "true")],
    Some(rules),
  );
  case(
    &[
      (Scope::Global, SettingKey::DeleteMerged, "true"),
      (project, SettingKey::Cleanup, "off"),
    ],
    None,
  );
  case(
    &[
      (Scope::Global, SettingKey::DeleteMerged, "true"),
      (project, SettingKey::DeleteMerged, "false"),
    ],
    Some(rules),
  );
  case(
    &[
      (Scope::Global, SettingKey::DeleteInactive, "8"),
      (project, SettingKey::Cleanup, "custom"),
      (project, SettingKey::DeleteMerged, "true"),
      (project, SettingKey::Keep, "any"),
    ],
    Some(Rules {
      inactive: None,
      keep: Keep::Any,
      merged: true,
      unchanged: false,
    }),
  );
}

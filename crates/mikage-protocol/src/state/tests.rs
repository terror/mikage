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

fn archived(history: &History) -> Event {
  Event::ThreadArchived { id: history.thread }
}

fn cancelled(history: &History) -> Event {
  Event::RunCancelled { id: history.run }
}

fn closed(history: &History) -> Event {
  Event::ThreadClosed { id: history.thread }
}

fn completed(history: &History) -> Event {
  Event::RunCompleted {
    id: history.run,
    stop_reason: StopReason::EndTurn,
    transcript: Transcript::default(),
  }
}

fn edited(history: &History) -> Event {
  Event::RunEdited {
    attachments: vec!["/bar".parse().unwrap()],
    id: history.run,
    prompt: "baz".into(),
  }
}

fn ended(history: &History) -> Event {
  Event::SessionEnded {
    id: history.session,
  }
}

fn halted(history: &History) -> Event {
  Event::QueuePaused {
    thread: history.thread,
  }
}

fn paused(history: &History) -> Event {
  Event::AutomationPaused {
    id: history.automation,
  }
}

fn pinned(history: &History) -> Event {
  Event::ThreadPinned { id: history.thread }
}

fn readied(history: &History) -> Event {
  Event::WorktreeAdded {
    base: None,
    branch: None,
    remote: None,
    thread: history.thread,
  }
}

fn requested(history: &History) -> Event {
  Event::ApprovalRequested {
    detail: ToolDetail::default(),
    id: history.approval,
    input: false,
    options: Vec::new(),
    session: history.session,
    title: "foo".into(),
  }
}

fn resolved(history: &History) -> Event {
  Event::ApprovalResolved {
    id: history.approval,
    response: ApprovalResponse::Selected {
      option: "foo".into(),
    },
  }
}

fn resumed(history: &History) -> Event {
  Event::QueueResumed {
    thread: history.thread,
  }
}

fn rewound(history: &History) -> Event {
  Event::ThreadRewound {
    run: history.run,
    thread: history.thread,
  }
}

fn suggested(prompt: &str) -> impl Fn(&History) -> Event {
  move |history| Event::PromptSuggested {
    prompt: prompt.into(),
    run: history.run,
  }
}

fn summarized(first: usize, summary: &str) -> impl Fn(&History) -> Event {
  move |history| Event::StepsSummarized {
    first,
    run: history.run,
    summary: summary.into(),
  }
}

fn tool() -> Item {
  Item::ToolCall {
    detail: ToolDetail::default(),
    id: "foo".into(),
    status: ToolCallStatus::Completed,
    title: "bar".into(),
  }
}

fn updated(index: usize, item: Item) -> impl FnOnce(&History) -> Event {
  move |history| Event::ItemUpdated {
    index,
    item,
    run: history.run,
  }
}

fn viewed(history: &History) -> Event {
  Event::ThreadViewed {
    run: history.run,
    thread: history.thread,
  }
}

#[test]
fn apply() {
  let history = History::default()
    .thread("foo")
    .session()
    .runs("foo")
    .event(updated(0, Item::Message { text: "foo".into() }))
    .asks();

  assert_eq!(
    history
      .state()
      .pending_approvals()
      .map(|(id, _)| id)
      .collect::<Vec<_>>(),
    [history.approval],
  );

  let history = history
    .event(resolved)
    .completes("bar")
    .event(|history| Event::SessionCommands {
      commands: vec![SlashCommand {
        description: "foo".into(),
        hint: Some("bar".into()),
        name: "baz".into(),
      }],
      id: history.session,
    })
    .event(|history| Event::SessionConfigured {
      id: history.session,
      options: vec![ConfigOption {
        category: None,
        current: "bar".into(),
        id: "foo".into(),
        name: "baz".into(),
        values: Vec::new(),
      }],
    })
    .event(|history| Event::SessionJobs {
      id: history.session,
      jobs: vec![Job {
        id: "foo".into(),
        kind: JobKind::Command,
        started: None,
        title: "bar".into(),
      }],
    })
    .event(|history| Event::ThreadConfigured {
      id: history.thread,
      option: "foo".into(),
      value: "bar".into(),
    })
    .event(|history| Event::ThreadRenamed {
      id: history.thread,
      title: "qux".into(),
    })
    .event(pinned)
    .event(|history| Event::ThreadUnpinned { id: history.thread })
    .event(ended)
    .event(closed);

  assert_eq!(history.state().pending_approvals().count(), 0);

  assert_eq!(
    *history.state(),
    State {
      approvals: [(
        history.approval,
        Approval {
          detail: ToolDetail {
            input: Some("foo".into()),
            kind: ToolKind::Execute,
            ..ToolDetail::default()
          },
          index: 1,
          input: false,
          options: vec![ApprovalOption {
            id: "foo".into(),
            kind: ApprovalOptionKind::AllowOnce,
            name: "bar".into(),
          }],
          run: Some(history.run),
          session: history.session,
          state: ApprovalState::Resolved {
            response: ApprovalResponse::Selected {
              option: "foo".into(),
            },
          },
          title: "foo".into(),
        },
      )]
      .into_iter()
      .collect(),
      automations: BTreeMap::new(),
      cleanup: None,
      clones: BTreeMap::new(),
      contexts: BTreeMap::new(),
      harnesses: BTreeMap::new(),
      projects: [(
        history.project,
        Project {
          name: "foo".into(),
          root: "/foo".into(),
          scratch: false,
        },
      )]
      .into(),
      quotas: BTreeMap::new(),
      runs: [(
        history.run,
        Run {
          attachments: vec!["/foo".parse().unwrap()],
          changes: Vec::new(),
          checkpoint: None,
          end: None,
          ended: None,
          fresh: false,
          origin: Origin::User,
          prompt: "foo".into(),
          rewound: false,
          session: Some(history.session),
          started: None,
          state: RunState::Completed {
            stop_reason: StopReason::EndTurn,
          },
          steer: false,
          steered: None,
          suggestion: None,
          summaries: BTreeMap::new(),
          thread: history.thread,
          transcript: vec![Item::Message { text: "bar".into() }].into(),
        },
      )]
      .into_iter()
      .collect(),
      sessions: [(
        history.session,
        Session {
          capabilities: [Capability::Steer].into_iter().collect(),
          commands: vec![SlashCommand {
            description: "foo".into(),
            hint: Some("bar".into()),
            name: "baz".into(),
          }],
          harness: "foo".parse().unwrap(),
          jobs: Vec::new(),
          native: Some("bar".into()),
          options: vec![ConfigOption {
            category: None,
            current: "bar".into(),
            id: "foo".into(),
            name: "baz".into(),
            values: Vec::new(),
          }],
          since: None,
          state: SessionState::Ended { at: None },
          thread: history.thread,
        },
      )]
      .into(),
      settings: Settings::default(),
      tasks: BTreeMap::new(),
      threads: [(
        history.thread,
        Thread {
          archived: false,
          base: None,
          branch: None,
          changes: Vec::new(),
          commit: None,
          config: [("foo".into(), "bar".into())].into(),
          fork: None,
          harness: Some("foo".parse().unwrap()),
          maker: None,
          named: None,
          parent: None,
          project: history.project,
          pull_request: None,
          remote: None,
          renamed: true,
          request: WorktreeRequest::default(),
          setup: Setup::default(),
          state: ThreadState::Closed,
          title: "qux".into(),
          uncommitted: false,
          upstream: None,
          viewed: None,
          worktree: format!("/{}", history.thread).into(),
          worktree_state: WorktreeState::Ready,
        },
      )]
      .into(),
      usage: Vec::new(),
    },
  );
}

#[test]
fn automation() {
  let history = History::default()
    .thread("foo")
    .automates("bar")
    .event(paused);

  let (id, spec, thread) =
    (history.automation, history.spec("bar"), history.thread);

  assert_eq!(
    history.state().automations()[&id],
    Automation {
      runs: Vec::new(),
      skipped: None,
      spec: spec.clone(),
      state: AutomationState::Paused,
      thread: None,
    },
  );

  let history = history.events([
    Event::AutomationResumed {
      id,
      next: Some(Timestamp::from(2)),
    },
    Event::AutomationSkipped {
      id,
      next: Some(Timestamp::from(3)),
      reason: "foo".into(),
    },
  ]);

  assert_eq!(
    history.state().automations()[&id],
    Automation {
      runs: Vec::new(),
      skipped: Some("foo".into()),
      spec: spec.clone(),
      state: AutomationState::Active {
        next: Some(Timestamp::from(3)),
      },
      thread: None,
    },
  );

  let history = history
    .event(|_| Event::AutomationThreaded { id, thread })
    .queues("foo")
    .event(|history| Event::AutomationTriggered {
      id,
      next: Some(Timestamp::from(4)),
      run: history.run,
      thread,
    })
    .event(|_| Event::AutomationUpdated {
      id,
      next: Some(Timestamp::from(5)),
      spec: spec.clone(),
    });

  assert_eq!(
    history.state().automations()[&id],
    Automation {
      runs: vec![history.run],
      skipped: None,
      spec,
      state: AutomationState::Active {
        next: Some(Timestamp::from(5)),
      },
      thread: Some(thread),
    },
  );

  let history = history.event(|_| Event::AutomationDeleted { id });

  assert!(history.state().automations().is_empty());
}

#[test]
fn endings() {
  #[track_caller]
  fn case(
    end: fn(History) -> History,
    state: &RunState,
    transcript: &[Item],
    reason: &str,
  ) {
    let history = end(
      History::default()
        .thread("foo")
        .session()
        .runs("foo")
        .asks(),
    );

    let run = &history.state().runs()[&history.run];

    assert_eq!((&run.state, run.transcript.items()), (state, transcript),);

    assert_eq!(
      history.state().approvals()[&history.approval].state,
      ApprovalState::Expired {
        reason: reason.into(),
      },
    );
  }

  fn compaction(state: CompactionState) -> Item {
    Item::Compaction {
      id: "foo".into(),
      state,
    }
  }

  fn retry(state: RetryState) -> Item {
    Item::Retry(Retry {
      attempt: 1,
      limit: None,
      reason: "foo".into(),
      state,
    })
  }

  let message = [Item::Message { text: "baz".into() }];

  case(
    |history| history.completes("baz"),
    &RunState::Completed {
      stop_reason: StopReason::EndTurn,
    },
    &message,
    "turn ended",
  );

  case(
    |history| history.fails("bar", "baz"),
    &RunState::Failed {
      message: "bar".into(),
    },
    &message,
    "bar",
  );

  case(
    |history| {
      history
        .event(updated(0, compaction(CompactionState::Running)))
        .event(updated(1, retry(RetryState::Retrying { wait: None })))
        .event(ended)
    },
    &RunState::Failed {
      message: "session ended".into(),
    },
    &[
      compaction(CompactionState::Stopped),
      retry(RetryState::Stopped),
    ],
    "session ended",
  );
}

#[test]
fn git_guards() {
  #[track_caller]
  fn case(history: &History, id: ThreadId, expected: [&str; 3]) {
    let state = history.state();

    assert_eq!(
      [
        state.committable(id),
        state.pullable(id),
        state.switchable(id)
      ]
      .map(|guard| guard
        .map_or_else(|error| error.to_string(), |()| String::new())),
      expected.map(|error| error.replace("ID", &id.to_string())),
    );
  }

  const CLOSED: &str = "thread `ID` is closed";

  const COMMITTING: &str = "thread `ID` already has a commit in progress";

  const PULL: &str =
    "A run is queued or running in this worktree. Pull when it finishes.";

  const SWITCH: &str = "A run is queued or running in this worktree. Switch \
                        branches when it finishes.";

  const SWITCH_COMMITTING: &str = "A git action is in progress in this \
                                   worktree. Switch branches when it finishes.";

  const UNREADY: &str = "thread `ID` has no ready worktree";

  let history = History::default().adds("foo");

  let thread = history.thread;

  case(&history, thread, [UNREADY; 3]);

  let history = history.event(readied);

  case(&history, thread, [""; 3]);

  let project = history.project;

  let worktree = history.state().threads()[&thread].worktree.clone();

  let other = ThreadId::generate();

  let history = history.event(|_| Event::ThreadCreated {
    id: other,
    parent: Some(thread),
    pending: false,
    project,
    title: "bar".into(),
    worktree,
  });

  let running = history.clone().on(other).queues("foo");

  case(&running, thread, ["", PULL, SWITCH]);
  case(&running, other, ["", PULL, SWITCH]);

  let committing = history.clone().event(|_| Event::WorktreeCommitting {
    message: None,
    publish: Publish::Commit,
    thread,
  });

  case(
    &committing,
    thread,
    [COMMITTING, COMMITTING, SWITCH_COMMITTING],
  );

  case(&committing, other, ["", "", SWITCH_COMMITTING]);

  let closed = history.event(|_| Event::ThreadClosed { id: thread });

  case(&closed, thread, [CLOSED; 3]);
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
fn mcp_servers() {
  let mut state = State::default();

  let change = |key: &str, value: Option<&str>| {
    let key = key.parse::<SettingKey>().unwrap();

    Event::SettingChanged {
      value: Some(
        value.map_or(SettingValue::Bool(true), |value| key.value(value)),
      ),
      key,
      scope: Scope::Global,
    }
  };

  for (key, value) in [
    ("mcp.foo.command", Some("bar")),
    ("mcp.foo.args", Some(r#"["baz"]"#)),
    ("mcp.foo.env.QUX", Some("quux")),
    ("mcp.foo.env.BOB", Some("")),
    ("mcp.foo.secret.BOB", None),
    ("mcp.foo.header.Foo", None),
    ("mcp.bar.url", Some("https://bar")),
    ("mcp.bar.header.Foo", None),
    ("mcp.bar.args", Some(r#"["baz"]"#)),
    ("mcp.bar.enabled", Some("false")),
    ("mcp.baz.env.FOO", Some("bar")),
  ] {
    state.apply(&change(key, value)).unwrap();
  }

  assert_eq!(
    state.settings().mcp_servers(),
    [
      McpServerInfo {
        enabled: false,
        name: "bar".parse().unwrap(),
        transport: McpTransport::Url {
          headers: ["Foo".into()].into(),
          url: "https://bar".into(),
        },
      },
      McpServerInfo {
        enabled: true,
        name: "foo".parse().unwrap(),
        transport: McpTransport::Command {
          args: vec!["baz".into()],
          command: "bar".into(),
          env: [("QUX".into(), "quux".into())].into(),
          secrets: ["BOB".into()].into(),
        },
      },
    ],
  );

  for (key, value, expected) in [
    (
      "mcp.foo.url",
      "https://foo",
      "setting `mcp.foo.url` cannot be set while `mcp.foo.command` is: an \
       MCP server has a command or a URL, not both",
    ),
    (
      "mcp.bar.command",
      "foo",
      "setting `mcp.bar.command` cannot be set while `mcp.bar.url` is: an \
       MCP server has a command or a URL, not both",
    ),
    (
      "mcp.bar.url",
      "foo",
      "setting `mcp.bar.url` must be an `http://` or `https://` URL, not \
       `foo`",
    ),
  ] {
    assert_eq!(
      state
        .apply(&change(key, Some(value)))
        .unwrap_err()
        .to_string(),
      expected,
    );
  }
}

#[test]
fn jobs() {
  let jobs = [Job {
    id: "foo".into(),
    kind: JobKind::Command,
    started: None,
    title: "bar".into(),
  }];

  let history = History::default().thread("foo").session().event(|history| {
    Event::SessionJobs {
      id: history.session,
      jobs: jobs.to_vec(),
    }
  });

  assert_eq!(
    history.state().jobs(history.thread),
    Some((history.session, jobs.as_slice())),
  );

  assert_eq!(history.state().jobs(ThreadId::generate()), None);
}

#[test]
fn reopen() {
  let history = History::default().thread("foo");

  let id = history.thread;

  let thread = |history: &History| history.state().threads()[&id].clone();

  let history = history.event(halted);

  assert!(thread(&history).paused());

  let history = history.event(resumed);

  assert!(!thread(&history).paused());

  let history = history.event(halted).event(|_| Event::ThreadPinned { id });

  assert!(thread(&history).pinned());

  let history = history.event(|_| Event::ThreadClosed { id });

  assert_eq!(thread(&history).state, ThreadState::Closed);

  let history = history.event(|_| Event::ThreadReopened { id });

  assert_eq!(
    (thread(&history).state, thread(&history).worktree_state),
    (
      ThreadState::Open(Open {
        returned: true,
        ..Open::default()
      }),
      WorktreeState::Adding,
    ),
  );

  let history = history.event(resumed);

  assert!(!thread(&history).paused());
}

#[test]
fn decide() {
  let decided = |history: &History, command: &Command| {
    history.state().decide(command).unwrap()
  };

  let history = History::default()
    .thread("foo")
    .session()
    .runs("foo")
    .steers("bar");

  let (run, thread) = (history.run, history.thread);

  let promote = Command::MoveRun { before: None, run };

  assert_eq!(
    history.state().decide(&promote).unwrap_err().to_string(),
    format!("run `{run}` is steering the running run"),
  );

  let title = " baz ".into();

  assert_eq!(
    decided(&history, &Command::RenameThread { thread, title }),
    Some(Event::ThreadRenamed {
      id: thread,
      title: "baz".into(),
    }),
  );

  let unread = Command::MarkUnread { thread };

  let view = Command::ViewThread { run, thread };

  assert_eq!(decided(&history, &unread), None);

  assert_eq!(decided(&history, &view), Some(viewed(&history)));

  let history = history.event(viewed);

  let forgotten = Event::ThreadUnread { id: thread };

  assert_eq!(decided(&history, &unread), Some(forgotten));

  assert_eq!(decided(&history, &view), None);
}

#[test]
fn delete() {
  let history = History::default().thread("bar").queues("foo");

  let other = history.thread;

  let history = history
    .thread("foo")
    .automates("foo")
    .event(|history| Event::AutomationThreaded {
      id: history.automation,
      thread: history.thread,
    })
    .queues("foo")
    .event(|history| Event::AutomationTriggered {
      id: history.automation,
      next: None,
      run: history.run,
      thread: history.thread,
    })
    .session()
    .starts()
    .asks();

  let (run, thread) = (history.run, history.thread);

  let history = history.delegates("foo", "foo");

  let child = history.thread;

  let inbound = TaskId::generate();

  let history = history
    .on(thread)
    .enqueues(Origin::Task { task: inbound }, "foo", false)
    .event(|history| Event::TaskCreated {
      child: thread,
      id: inbound,
      parent: other,
      parent_run: None,
      run: history.run,
      title: "foo".into(),
    })
    .event(cancelled);

  let mut expected = history.state().clone();

  expected.approvals = Approvals::default();

  expected.runs = history
    .state()
    .runs()
    .iter()
    .filter(|(_, run)| run.thread != thread)
    .map(|(id, run)| (*id, run.clone()))
    .collect();

  expected.sessions.clear();

  expected.tasks.clear();

  expected.threads.remove(&thread);

  expected.threads.get_mut(&child).unwrap().parent = None;

  let automation = expected.automations.get_mut(&history.automation).unwrap();

  automation.runs.clear();

  automation.thread = None;

  let history = history
    .event(|_| Event::RunCompleted {
      id: run,
      stop_reason: StopReason::EndTurn,
      transcript: Transcript::default(),
    })
    .event(ended)
    .event(|_| Event::ThreadDeleted { id: thread });

  assert_eq!(*history.state(), expected);
}

#[test]
fn queue() {
  #[track_caller]
  fn case(finish: fn(History) -> History, state: &RunState, started: bool) {
    let history = History::default().thread("foo").session();

    let origin = Origin::Agent {
      thread: history.thread,
    };

    let history = finish(history.enqueues(origin, "foo", false));

    assert_eq!(
      history.state().runs()[&history.run],
      Run {
        attachments: vec!["/foo".parse().unwrap()],
        changes: Vec::new(),
        checkpoint: None,
        end: None,
        ended: None,
        fresh: false,
        origin,
        prompt: "foo".into(),
        rewound: false,
        session: started.then_some(history.session),
        started: None,
        state: state.clone(),
        steer: false,
        steered: None,
        suggestion: None,
        summaries: BTreeMap::new(),
        thread: history.thread,
        transcript: Transcript::default(),
      },
    );
  }

  fn failed(history: &History) -> Event {
    Event::RunFailed {
      id: history.run,
      message: "bar".into(),
      transcript: Transcript::default(),
    }
  }

  let failure = RunState::Failed {
    message: "bar".into(),
  };

  case(|history| history, &RunState::Queued, false);

  case(
    |history| history.event(cancelled),
    &RunState::Cancelled,
    false,
  );

  case(|history| history.event(failed), &failure, false);

  case(History::starts, &RunState::Running, true);

  case(|history| history.starts().event(failed), &failure, true);
}

#[test]
fn limit() {
  #[track_caller]
  fn case(history: &History, expected: Option<UsageLimit>, progress: Progress) {
    let state = history.state();

    assert_eq!(
      (
        state.limit(history.thread).map(|(_, limit)| limit),
        state.progress(history.thread),
      ),
      (expected, progress),
    );
  }

  let at = Timestamp::from(1);

  let resets = Some(UsageLimit::Resets { at });

  let resuming = Some(UsageLimit::Resuming { at });

  let schedule = |history: &History| Event::QueueResuming {
    at,
    thread: history.thread,
  };

  let running = History::default().thread("foo").session().runs("foo");

  case(&running, None, Progress::Working);

  case(
    &running.clone().limits(None),
    Some(UsageLimit::Unknown),
    Progress::Limited,
  );

  let not_limited = format!(
    "thread `{}` is not at a usage limit that resets",
    running.thread,
  );

  running.rejects(schedule, &not_limited);

  running.clone().limits(None).rejects(schedule, &not_limited);

  let limited = running.clone().limits(Some(at));

  case(&limited, resets, Progress::Limited);

  case(&limited.clone().queues("bar"), None, Progress::Working);

  case(
    &limited.clone().queues("bar").event(cancelled),
    resets,
    Progress::Limited,
  );

  let held = limited.clone().event(halted).queues("bar");

  case(&held, resets, Progress::Limited);

  let scheduled = held.event(schedule);

  case(&scheduled, resuming, Progress::Limited);

  case(&scheduled.clone().event(halted), resets, Progress::Limited);

  case(&scheduled.event(resumed), None, Progress::Working);

  let scheduled = limited.event(schedule);

  case(&scheduled, resuming, Progress::Limited);

  case(
    &scheduled.clone().event(archived),
    resets,
    Progress::Limited,
  );

  case(&scheduled.clone().event(rewound), None, Progress::Idle);

  case(
    &scheduled.event(ended).event(closed),
    resets,
    Progress::Limited,
  );
}

#[test]
fn remove_project() {
  let configured = |history: &History| Event::SettingChanged {
    key: SettingKey::Harness,
    scope: Scope::Project(history.project),
    value: Some(SettingKey::Harness.value("foo")),
  };

  let kept = History::default().event(configured);

  let removed =
    kept
      .clone()
      .project("bar")
      .event(configured)
      .event(|history| Event::ProjectRemoved {
        id: history.project,
      });

  assert_eq!(removed.state(), kept.state());

  let recreated = removed.event(|history| Event::ProjectCreated {
    id: history.project,
    name: "bar".into(),
    root: "/bar".into(),
  });

  assert_eq!(recreated.state().projects().len(), 2);
}

#[test]
fn rewind() {
  let history = History::default()
    .thread("foo")
    .session()
    .runs("foo")
    .fails("bar", "baz");

  let History {
    run: earlier,
    session,
    thread,
    ..
  } = history;

  let files = vec![FileChange {
    additions: 1,
    deletions: 2,
    path: "foo".into(),
  }];

  let history = history
    .enqueues(Origin::Agent { thread }, "foo", false)
    .event(|history| Event::RunCheckpointed {
      checkpoint: "baz".into(),
      id: history.run,
    })
    .starts()
    .event(|history| Event::RunDiffed {
      checkpoint: "qux".into(),
      files: files.clone(),
      id: history.run,
    })
    .completes("bar");

  let run = history.run;

  let history = history.runs("foo").completes("bar");

  let later = history.run;

  let history = history
    .thread("bar")
    .session()
    .runs("foo")
    .completes("bar")
    .event(|_| Event::ThreadRewound { run, thread });

  let state = history.state();

  assert_eq!(state.forkable(thread), Some(earlier));

  assert_eq!(
    state.runs()[&run],
    Run {
      attachments: vec!["/foo".parse().unwrap()],
      changes: files,
      checkpoint: Some("baz".into()),
      end: Some("qux".into()),
      ended: None,
      fresh: false,
      origin: Origin::Agent { thread },
      prompt: "foo".into(),
      rewound: true,
      session: Some(session),
      started: None,
      state: RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      steer: false,
      steered: None,
      suggestion: None,
      summaries: BTreeMap::new(),
      thread,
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
      (run, true),
      (later, true),
      (history.run, false),
    ],
  );

  assert_eq!(state.sessions()[&session].native, None);

  assert_eq!(
    state.sessions()[&history.session].native,
    Some("bar".into()),
  );
}

#[test]
fn fork() {
  fn forked(history: History, maker: ThreadId, run: RunId) -> History {
    history.thread("foo").event(|history| Event::ThreadForked {
      id: history.thread,
      maker: Some(maker),
      run,
    })
  }

  let conversation = |history: &History| {
    history
      .state()
      .conversation(history.thread)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>()
  };

  let history = History::default().thread("foo");

  let maker = history.thread;

  let history = history
    .thread("foo")
    .event(|history| Event::ThreadConfigured {
      id: history.thread,
      option: "foo".into(),
      value: "bar".into(),
    })
    .session()
    .runs("foo")
    .completes("bar");

  let History {
    run: earlier,
    session,
    thread,
    ..
  } = history;

  let history = history
    .runs("foo")
    .completes("bar")
    .event(|history| Event::ThreadRewound {
      run: history.run,
      thread,
    })
    .runs("foo")
    .completes("bar");

  let run = history.run;

  let history = forked(history.runs("foo").completes("bar"), maker, run)
    .session()
    .runs("foo")
    .completes("bar");

  let (child, child_run) = (history.thread, history.run);

  let history = forked(history, thread, child_run);

  let fork = &history.state().threads()[&child];

  assert_eq!(
    fork.fork,
    Some(Fork {
      runs: vec![earlier, run],
      side: false,
      thread,
    }),
  );

  assert_eq!(fork.config, [("foo".into(), "bar".into())].into());

  assert_eq!(fork.harness, Some("foo".parse().unwrap()));

  assert_eq!(conversation(&history), [earlier, run, child_run]);

  let history = [
    Event::ThreadRewound {
      run: earlier,
      thread,
    },
    Event::SessionEnded { id: session },
    Event::ThreadDeleted { id: thread },
  ]
  .into_iter()
  .fold(history, |history, event| {
    let history = history.event(|_| event);

    assert_eq!(conversation(&history).last(), Some(&child_run));

    history
  });

  let threads = history.state().threads();

  assert_eq!(threads[&child].fork, None);

  assert_eq!(threads[&child].maker, Some(maker));

  assert_eq!(threads[&history.thread].maker, None);

  assert_eq!(
    threads[&history.thread].fork,
    Some(Fork {
      runs: vec![child_run],
      side: false,
      thread: child,
    }),
  );
}

#[test]
fn side_chat() {
  let started =
    |history: &History| Event::SideChatStarted { id: history.thread };

  let history = History::default().thread("foo");

  let thread = history.thread;

  let history = history.child("bar");

  history.rejects(started, &format!("thread `{thread}` has not started"));

  let history = history.on(thread).session().runs("foo").completes("bar");

  let finished = history.run;

  let history = history.runs("foo").child("bar").event(started);

  let side = history.thread;

  assert_eq!(
    history.state().threads()[&side].fork,
    Some(Fork {
      runs: vec![finished],
      side: true,
      thread,
    }),
  );

  history.rejects(
    started,
    &format!("thread `{side}` already has a conversation"),
  );

  let alone = history.clone().thread("baz");

  alone.rejects(started, &format!("thread `{}` has no parent", alone.thread));
}

#[test]
fn side_chat_conflict() {
  #[track_caller]
  fn case(kind: ToolKind, expected: bool) {
    let history = History::default()
      .thread("foo")
      .session()
      .runs("foo")
      .completes("bar");

    let (thread, worktree) = (
      history.thread,
      history.state().threads()[&history.thread].worktree.clone(),
    );

    let side = ThreadId::generate();

    let project = history.project;

    let history = history
      .event(|_| Event::ThreadCreated {
        id: side,
        parent: Some(thread),
        pending: false,
        project,
        title: "bar".into(),
        worktree,
      })
      .event(|_| Event::SideChatStarted { id: side })
      .on(side)
      .session()
      .runs("foo")
      .event(|history| Event::RunCompleted {
        id: history.run,
        stop_reason: StopReason::EndTurn,
        transcript: vec![Item::ToolCall {
          detail: ToolDetail {
            kind,
            ..ToolDetail::default()
          },
          id: "foo".into(),
          status: ToolCallStatus::Completed,
          title: "bar".into(),
        }]
        .into(),
      });

    assert_eq!(history.state().side_chat_conflict(thread), expected);
  }

  case(ToolKind::Delete, true);
  case(ToolKind::Edit, true);
  case(ToolKind::Execute, true);
  case(ToolKind::Fetch, false);
  case(ToolKind::Move, true);
  case(ToolKind::Other, true);
  case(ToolKind::Read, false);
  case(ToolKind::Search, false);
  case(ToolKind::Think, false);
}

#[test]
fn spent() {
  let used = |amount, currency: &'static str| {
    move |history: &History| Event::UsageRecorded {
      at: Timestamp::from(0),
      run: history.run,
      usage: Usage {
        cost: Some(Cost {
          amount,
          currency: currency.into(),
        }),
        ..Usage::default()
      },
    }
  };

  let history = History::default()
    .thread("foo")
    .session()
    .runs("foo")
    .event(used(4.0, "bar"))
    .event(used(1.0, "foo"))
    .event(used(2.0, "foo"));

  let state = history.state();

  assert_eq!(state.spent("qux"), None);

  let native = state.sessions()[&history.session].native.clone().unwrap();

  assert_eq!(
    state.spent(&native),
    Some(Cost {
      amount: 3.0,
      currency: "foo".into(),
    }),
  );
}

#[test]
fn since() {
  let context = ContextWindow { size: 4, used: 2 };

  let history = History::default()
    .thread("foo")
    .session()
    .runs("foo")
    .event(|history| Event::UsageRecorded {
      at: Timestamp::from(0),
      run: history.run,
      usage: Usage {
        context: Some(context),
        ..Usage::default()
      },
    })
    .completes("bar");

  let thread = history.thread;

  let known = |history: &History| {
    let state = history.state();

    (state.since(thread), state.context(thread))
  };

  let history = history.freshens("foo");

  assert_eq!(known(&history), (None, Some(context)));

  let history = history.event(cancelled);

  assert_eq!(known(&history), (None, Some(context)));

  let history = history.freshens("foo").fails("bar", "");

  let failed = history.run;

  assert_eq!(known(&history), (Some(failed), None));

  let history = history
    .runs("foo")
    .event(|history| Event::UsageRecorded {
      at: Timestamp::from(0),
      run: history.run,
      usage: Usage {
        context: Some(context),
        ..Usage::default()
      },
    })
    .completes("bar")
    .freshens("foo")
    .starts();

  let fresh = history.run;

  assert_eq!(known(&history), (Some(fresh), None));

  let history = history.completes("bar").runs("foo").completes("bar");

  let rewound = history.run;

  let history = history.event(|_| Event::ThreadRewound {
    run: rewound,
    thread,
  });

  assert_eq!(history.state().since(thread), Some(fresh));

  let history = history
    .thread("foo")
    .event(|history| Event::ThreadForked {
      id: history.thread,
      maker: None,
      run: fresh,
    })
    .session();

  let (fork, session) = (history.thread, history.session);

  let since = |history: &History| {
    let state = history.state();

    (state.since(fork), state.sessions()[&session].since)
  };

  assert_eq!(since(&history), (Some(fresh), Some(fresh)));

  let history = history.event(|_| Event::ThreadRewound { run: fresh, thread });

  assert_eq!(history.state().since(thread), Some(failed));

  assert_eq!(since(&history), (Some(fresh), Some(fresh)));

  let live = history
    .state()
    .live_sessions(thread)
    .map(|(id, _)| Event::SessionEnded { id })
    .collect::<Vec<Event>>();

  let history = history
    .events(live)
    .event(|_| Event::ThreadDeleted { id: thread });

  assert_eq!(since(&history), (None, None));
}

#[test]
fn reorder() {
  let history = History::default().thread("foo").session().runs("foo");

  let thread = history.thread;

  let history = history.queues("foo");

  let first = history.run;

  let history = history.queues("bar");

  let second = history.run;

  let history = history.queues("baz");

  let third = history.run;

  let history = history.steers("qux");

  let steer = history.run;

  let history = history.freshens("quux");

  let fresh = history.run;

  let queue = |history: &History| {
    history
      .state()
      .queue(thread)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>()
  };

  let moved = |id, before| move |_: &History| Event::RunMoved { before, id };

  let steered = |id| move |_: &History| Event::RunSteered { id };

  let history = history.event(moved(third, Some(first)));

  assert_eq!(queue(&history), [steer, third, first, second, fresh]);

  let history = history.event(moved(third, None));

  assert_eq!(queue(&history), [steer, first, second, fresh, third]);

  let history = history.event(steered(second));

  assert_eq!(queue(&history), [steer, second, first, fresh, third]);

  assert!(history.state().runs()[&second].steer);

  history
    .rejects(
      moved(first, Some(first)),
      &format!("run `{first}` cannot move before run `{first}`"),
    )
    .rejects(
      moved(first, Some(steer)),
      &format!("run `{first}` cannot move before run `{steer}`"),
    )
    .rejects(
      steered(fresh),
      &format!("run `{fresh}` starts a new session"),
    )
    .rejects(
      steered(second),
      &format!("run `{second}` is already a steer"),
    );
}

#[test]
fn steer() {
  let history = History::default().thread("foo").session().runs("foo");

  let History {
    run,
    session,
    thread,
    ..
  } = history;

  let history = history.queues("foo");

  let queued = history.run;

  let history = history.steers("bar");

  let steered = history.run;

  let history = history.event(edited);

  assert_eq!(
    history.state().runs()[&steered],
    Run {
      attachments: vec!["/bar".parse().unwrap()],
      steer: true,
      ..Run::queued(thread, "baz".into())
    },
  );

  assert_eq!(
    history
      .state()
      .queue(thread)
      .into_iter()
      .map(|(id, run)| (id, run.steer))
      .collect::<Vec<(RunId, bool)>>(),
    [(steered, true), (queued, false)],
  );

  let started = |id| Event::RunStarted {
    id,
    prompt: "foo".into(),
    session,
  };

  let completed = |id| Event::RunCompleted {
    id,
    stop_reason: StopReason::EndTurn,
    transcript: Transcript::default(),
  };

  let viewed = |run| Event::ThreadViewed { run, thread };

  let rewound = |run| Event::ThreadRewound { run, thread };

  let runs = |history: &History| {
    history
      .state()
      .conversation(thread)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>()
  };

  let history = history.events([
    completed(run),
    started(steered),
    completed(steered),
    viewed(steered),
    started(queued),
    completed(queued),
    viewed(run),
  ]);

  assert_eq!(runs(&history), [run, steered, queued]);

  assert_eq!(history.state().threads()[&thread].viewed, Some(steered));

  assert_eq!(history.state().unread(thread), Some(queued));

  assert_eq!(
    runs(&history.clone().events([rewound(queued)])),
    [run, steered],
  );

  let history = history
    .events([rewound(steered), rewound(queued)])
    .thread("bar")
    .event(|history| Event::ThreadForked {
      id: history.thread,
      maker: None,
      run: queued,
    });

  assert_eq!(runs(&history), [run]);

  assert_eq!(
    history.state().threads()[&history.thread]
      .fork
      .as_ref()
      .unwrap()
      .runs,
    [run],
  );
}

#[test]
fn steered() {
  #[track_caller]
  fn case(
    stop_reason: StopReason,
    queue: impl FnOnce(History) -> History,
    expected: bool,
  ) {
    let history = History::default().thread("foo").session().runs("foo");

    let run = history.run;

    let history = queue(history);

    let next = history.run;

    let history = history.event(|_| Event::RunCompleted {
      id: run,
      stop_reason,
      transcript: Transcript::default(),
    });

    assert_eq!(
      history.state().runs()[&run].steered,
      expected.then_some(next),
    );
  }

  case(StopReason::Cancelled, |history| history.steers("bar"), true);

  case(StopReason::EndTurn, |history| history.steers("bar"), false);

  case(
    StopReason::Cancelled,
    |history| history.queues("bar"),
    false,
  );

  case(
    StopReason::Cancelled,
    |history| {
      history.steers("bar").event(|history| Event::QueuePaused {
        thread: history.thread,
      })
    },
    false,
  );
}

#[test]
fn steps_summarized() {
  let history = History::default()
    .thread("foo")
    .session()
    .runs("foo")
    .event(updated(0, tool()))
    .event(updated(1, Item::Message { text: "foo".into() }))
    .event(updated(2, tool()))
    .event(summarized(0, "foo"))
    .event(completed)
    .event(summarized(2, &"a".repeat(Run::SUMMARY_LEN)));

  assert_eq!(
    history.state().runs()[&history.run].summaries,
    [(0, "foo".into()), (2, "a".repeat(60))].into(),
  );
}

#[test]
fn suggestion() {
  #[track_caller]
  fn case(history: &History, expected: Option<&str>) {
    assert_eq!(
      history.state().suggestion(history.thread),
      expected.map(|prompt| (history.run, prompt)),
    );
  }

  let session = History::default().thread("foo").session();

  let done = session.clone().runs("foo").completes("bar");

  case(&done, None);

  let suggested = done.event(suggested("baz"));

  case(&suggested, Some("baz"));

  case(
    &suggested.clone().event(|history| Event::SettingChanged {
      key: SettingKey::Suggestions,
      scope: Scope::Project(history.project),
      value: Some(SettingValue::Bool(false)),
    }),
    None,
  );

  case(&suggested.clone().event(rewound), None);

  let queued = suggested.queues("foo");

  case(&queued, None);

  case(&queued.event(cancelled), None);
}

#[test]
fn task() {
  let history = History::default().thread("foo");

  let parent = history.thread;

  let history = history.delegates("foo", "foo");

  let History {
    run,
    task,
    thread: child,
    ..
  } = history;

  let history = history.steers("foo");

  let steered = history.run;

  let wake = RunId::generate();

  let outcome = TaskOutcome::Completed {
    result: "bar".into(),
  };

  let history = history.queues("foo").events([
    Event::TaskEnded {
      id: task,
      state: outcome.clone(),
      wake: Some(wake),
    },
    Event::TaskAcknowledged { id: task },
  ]);

  history.rejects(
    |_| Event::TaskEnded {
      id: task,
      state: TaskOutcome::Cancelled,
      wake: None,
    },
    &format!("task `{task}` already ended"),
  );

  let state = history.state();

  assert_eq!(state.threads()[&child].parent, Some(parent));

  assert_eq!(
    state.task_run(&state.tasks()[&task]).map(|(id, _)| id),
    Some(steered),
  );

  assert_eq!(
    state.tasks()[&task],
    Task {
      child,
      parent,
      parent_run: None,
      run,
      state: TaskState::Ended {
        delivery: Delivery::Acknowledged,
        outcome,
      },
      title: "foo".into(),
    },
  );
}

#[test]
fn triage() {
  let snoozed = |until: i64| {
    move |history: &History| Event::ThreadSnoozed {
      id: history.thread,
      until: Timestamp::from(until),
    }
  };

  let current = |history: &History| {
    let thread = &history.state().threads()[&history.thread];

    (thread.archived, thread.snoozed())
  };

  let history = History::default().thread("foo").event(archived);

  assert_eq!(current(&history), (true, None));

  let history = history
    .event(|history| Event::ThreadUnarchived { id: history.thread })
    .event(snoozed(1))
    .event(snoozed(2));

  assert_eq!(current(&history), (false, Some(Timestamp::from(2))));

  let history =
    history.event(|history| Event::ThreadWoke { id: history.thread });

  assert_eq!(current(&history), (false, None));

  let history = history.event(snoozed(1)).session().queues("foo");

  assert_eq!(current(&history), (false, Some(Timestamp::from(1))));

  let history = history.starts().asks();

  assert_eq!(current(&history), (false, None));

  let history = history
    .event(snoozed(1))
    .event(resolved)
    .completes("bar")
    .event(ended)
    .event(closed);

  assert_eq!(current(&history), (false, None));
}

#[test]
fn settles() {
  const DAY: Duration = Duration::from_hours(24);

  fn read(history: History) -> History {
    history.session().runs("foo").completes("bar").event(viewed)
  }

  fn returned(history: History) -> History {
    history
      .event(ended)
      .event(closed)
      .event(|history| Event::ThreadReopened { id: history.thread })
      .event(readied)
  }

  fn woke(history: History) -> History {
    history
      .event(|history| Event::ThreadSnoozed {
        id: history.thread,
        until: Timestamp::from(0),
      })
      .event(|history| Event::ThreadWoke { id: history.thread })
  }

  fn automated(history: History) -> History {
    history
      .automates("foo")
      .event(|history| Event::AutomationThreaded {
        id: history.automation,
        thread: history.thread,
      })
  }

  fn limited(history: History) -> History {
    history
      .runs("foo")
      .limits("2100-01-01T00:00:00Z".parse().ok())
      .event(viewed)
  }

  fn resuming(history: History) -> History {
    limited(history).event(|history| Event::QueueResuming {
      at: "2100-01-01T00:00:00Z".parse().unwrap(),
      thread: history.thread,
    })
  }

  fn set(scope: Scope, value: &str) -> Event {
    Event::SettingChanged {
      key: SettingKey::SettleInactive,
      scope,
      value: Some(SettingKey::SettleInactive.value(value)),
    }
  }

  #[track_caller]
  fn case(change: impl FnOnce(History) -> History, expected: bool) {
    let history = read(History::default().thread("foo"));

    let thread = history.thread;

    let history = change(history);

    let state = history.state();

    assert_eq!(
      state.settles(thread, state.activity(thread).unwrap() + 8 * DAY),
      expected,
    );
  }

  case(|history| history, true);
  case(|history| history.event(archived), false);
  case(
    |history| {
      history
        .event(archived)
        .event(|history| Event::ThreadUnarchived { id: history.thread })
    },
    false,
  );
  case(|history| history.event(pinned), false);
  case(
    |history| {
      history.event(|history| Event::ThreadSnoozed {
        id: history.thread,
        until: Timestamp::from(0),
      })
    },
    false,
  );
  case(woke, false);
  case(|history| read(woke(history).event(ended)), true);
  case(returned, false);
  case(|history| read(returned(history)), true);
  case(|history| history.queues("foo"), false);
  case(|history| history.queues("foo").event(halted), false);
  case(|history| history.runs("foo").asks(), false);
  case(|history| history.runs("foo").completes("bar"), false);
  case(|history| history.runs("foo").fails("bar", "baz"), false);
  case(limited, true);
  case(
    |history| history.runs("foo").limits(None).event(viewed),
    true,
  );
  case(resuming, false);
  case(|history| resuming(history).event(resumed), true);
  case(
    |history| {
      history.event(|history| Event::SessionJobs {
        id: history.session,
        jobs: vec![Job {
          id: "foo".into(),
          kind: JobKind::Command,
          started: None,
          title: "bar".into(),
        }],
      })
    },
    false,
  );
  case(
    |history| {
      history.event(|history| Event::WorktreeCommitting {
        message: None,
        publish: Publish::Commit,
        thread: history.thread,
      })
    },
    false,
  );
  case(|history| history.child("bar"), true);
  case(|history| history.child("bar").queues("foo"), false);
  case(
    |history| history.child("bar").child("baz").queues("foo"),
    false,
  );
  case(|history| resuming(history.child("bar").session()), false);
  case(automated, false);
  case(|history| automated(history).event(paused), true);
  case(
    |history| history.event(|_| set(Scope::Global, "off")),
    false,
  );
  case(|history| history.event(|_| set(Scope::Global, "9")), false);
  case(
    |history| {
      history
        .event(|_| set(Scope::Global, "off"))
        .event(|history| set(Scope::Project(history.project), "8"))
    },
    true,
  );

  let history = History::default().adds("foo");

  let state = history.state();

  assert!(!state.settles(
    history.thread,
    state.activity(history.thread).unwrap() + 8 * DAY
  ));

  let history = History::default().thread("foo").session().runs("foo");

  let end = history.state().activity(history.thread).unwrap() + DAY;

  for ended in [
    completed(&history),
    Event::RunLimited {
      id: history.run,
      message: "foo".into(),
      resets: None,
      transcript: Transcript::default(),
    },
  ] {
    let mut state = history.state().clone();

    state.apply_at(&ended, Some(end)).unwrap();

    state.apply(&viewed(&history)).unwrap();

    assert!(
      !state.settles(history.thread, end + 7 * DAY - Duration::from_millis(1))
    );

    assert!(state.settles(history.thread, end + 7 * DAY));
  }
}

#[test]
fn run_times() {
  #[track_caller]
  fn case(events: &[fn(&History) -> Event], expected: [Option<i64>; 3]) {
    let history = History::default().thread("foo").session().queues("foo");

    let mut state = history.state().clone();

    for (event, at) in events.iter().zip(1..) {
      state
        .apply_at(&event(&history), Some(Timestamp::from(at)))
        .unwrap();
    }

    let run = &state.runs()[&history.run];

    assert_eq!(
      [run.started, run.ended, run.finished()],
      expected.map(|at| at.map(Timestamp::from)),
    );
  }

  let cancelled = |history: &History| Event::RunCancelled { id: history.run };

  let completed = |history: &History| Event::RunCompleted {
    id: history.run,
    stop_reason: StopReason::Cancelled,
    transcript: Transcript::default(),
  };

  let started = |history: &History| Event::RunStarted {
    id: history.run,
    prompt: "foo".into(),
    session: history.session,
  };

  case(&[started], [Some(1), None, None]);
  case(&[started, completed], [Some(1), Some(2), Some(2)]);
  case(&[started, ended], [Some(1), Some(2), Some(2)]);
  case(&[cancelled], [None, Some(1), None]);
}

#[test]
fn unread() {
  let history = History::default().thread("foo").session().runs("foo");

  let (run, thread) = (history.run, history.thread);

  assert_eq!(history.state().unread(thread), None);

  let history = history.completes("bar");

  assert_eq!(history.state().unread(thread), Some(run));

  let other = RunId::generate();

  history.rejects(
    |_| Event::ThreadViewed { run: other, thread },
    &format!("run `{other}` not found"),
  );

  let history = history.event(|_| Event::ThreadViewed { run, thread });

  assert_eq!(history.state().unread(thread), None);

  let history = history.event(|_| Event::ThreadUnread { id: thread });

  assert_eq!(history.state().unread(thread), Some(run));
}

#[test]
fn quota() {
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

  let updated = |at: i64, used: f64| {
    move |history: &History| Event::QuotaUpdated {
      at: Timestamp::from(at),
      quota: quota(used),
      session: history.session,
    }
  };

  let history = History::default().thread("foo");

  history.rejects(
    updated(1, 1.0),
    &format!("session `{}` not found", history.session),
  );

  let history = history
    .session()
    .event(updated(1, 1.0))
    .event(updated(2, 2.0));

  assert_eq!(
    history.state().quotas(),
    &BTreeMap::from([(
      "foo".parse().unwrap(),
      QuotaEntry {
        at: Timestamp::from(2),
        quota: quota(2.0),
      },
    )]),
  );
}

#[test]
fn usage() {
  let usage = Usage {
    model: Some("foo".into()),
    tokens: Tokens {
      input: 1,
      ..Tokens::default()
    },
    ..Usage::default()
  };

  let recorded = |at: i64| {
    let usage = usage.clone();

    move |history: &History| Event::UsageRecorded {
      at: Timestamp::from(at),
      run: history.run,
      usage,
    }
  };

  let context = ContextWindow { size: 4, used: 2 };

  let history = History::default()
    .thread("foo")
    .session()
    .runs("foo")
    .event(|history| Event::UsageRecorded {
      at: Timestamp::from(0),
      run: history.run,
      usage: Usage {
        context: Some(context),
        ..Usage::default()
      },
    })
    .event(recorded(3))
    .event(recorded(1))
    .event(recorded(2));

  let entry = |at: i64| UsageEntry {
    at: Timestamp::from(at),
    harness: "foo".parse().unwrap(),
    run: history.run,
    session: history.session,
    usage: usage.clone(),
  };

  let state = history.state();

  assert_eq!(state.context(history.thread), Some(context));

  assert_eq!(state.usage()[1..], [entry(1), entry(2), entry(3)]);

  assert_eq!(
    state.usage_between(Timestamp::from(2), Timestamp::from(3)),
    [entry(2)],
  );

  assert_eq!(
    state
      .thread_usage(history.thread)
      .map(|entry| entry.at)
      .collect::<Vec<Timestamp>>(),
    [0, 1, 2, 3].map(Timestamp::from),
  );

  let history = history.completes("bar");

  history.rejects(
    recorded(1),
    &format!("run `{}` already finished", history.run),
  );

  let history = history.event(rewound);

  assert_eq!(history.state().context(history.thread), None);

  let history = history
    .event(ended)
    .event(|history| Event::ThreadDeleted { id: history.thread });

  assert_eq!(history.state().context(history.thread), None);

  assert_eq!(history.state().usage().len(), 4);
}

#[test]
fn named() {
  #[track_caller]
  fn case(worktree: fn(&History) -> String, expected: Option<&str>) {
    let history = History::default().adds("foo");

    let thread = ThreadId::generate();

    let history = history
      .event(|history| Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: true,
        project: history.project,
        title: "foo".into(),
        worktree: worktree(history).into(),
      })
      .event(|_| Event::WorktreeBranched {
        branch: Some("Bar".into()),
        remote: None,
        thread,
      })
      .event(|_| Event::WorktreeAdded {
        base: None,
        branch: Some("baz".into()),
        remote: None,
        thread,
      });

    let state = history.state();

    let thread = &state.threads()[&thread];

    assert_eq!(
      (thread.branch.as_deref(), thread.named.as_deref()),
      (Some("baz"), expected),
    );

    assert_eq!(
      ["bar", "BAZ", "foo"].map(|branch| state.branch_taken(branch)),
      [expected.is_some(), true, false],
    );
  }

  case(|_| "/bar".into(), Some("Bar"));
  case(|history| format!("/{}", history.thread), None);
  case(|_| "/foo".into(), None);

  let history = History::default().adds("foo");

  let thread = history.thread;

  let history = history.event(readied).event(|_| Event::WorktreeBranched {
    branch: Some("foo".into()),
    remote: None,
    thread,
  });

  assert_eq!(history.state().threads()[&thread].named, None);
}

#[test]
fn worktree() {
  #[track_caller]
  fn case(event: fn(&History) -> Event, expected: &WorktreeState) {
    let history = History::default().adds("foo");

    let thread = history.thread;

    let state = |history: &History| {
      history.state().threads()[&thread].worktree_state.clone()
    };

    assert_eq!(state(&history), WorktreeState::Adding);

    let history = history.event(event);

    history.rejects(
      event,
      &format!("thread `{thread}` has no worktree being added"),
    );

    assert_eq!(state(&history), *expected);
  }

  fn added(history: &History) -> Event {
    Event::WorktreeAdded {
      base: Some("foo".into()),
      branch: Some("bar".into()),
      remote: Some("baz".into()),
      thread: history.thread,
    }
  }

  case(added, &WorktreeState::Ready);

  case(
    |history| Event::WorktreeFailed {
      message: "foo".into(),
      thread: history.thread,
    },
    &WorktreeState::Failed {
      message: "foo".into(),
    },
  );

  let request = WorktreeRequest {
    base: Some("qux".into()),
    checkpoint: Some("quux".into()),
    fetch: Some("corge".into()),
  };

  let history = History::default()
    .adds("foo")
    .event(|history| Event::WorktreeRequested {
      request: request.clone(),
      thread: history.thread,
    })
    .event(|history| Event::WorktreeSetup {
      command: "foo".into(),
      thread: history.thread,
    });

  let thread = history.thread;

  let setup = history.state().threads()[&thread].clone();

  assert_eq!(
    (&setup.request, &setup.worktree_state),
    (&request, &WorktreeState::Setup),
  );

  let files = vec![FileChange {
    additions: 1,
    deletions: 2,
    path: "foo".into(),
  }];

  let history = history.event(added).event(|_| Event::WorktreeChanged {
    files: files.clone(),
    thread,
    uncommitted: true,
  });

  assert_eq!(
    history.state().threads()[&thread],
    Thread {
      base: Some("foo".into()),
      branch: Some("bar".into()),
      changes: files,
      named: Some("bar".into()),
      remote: Some("baz".into()),
      request: WorktreeRequest {
        base: Some("foo".into()),
        ..WorktreeRequest::default()
      },
      setup: Setup {
        stages: vec![SetupStage {
          ended: None,
          kind: StageKind::Command {
            command: "foo".into(),
          },
          started: None,
          status: StageStatus::Done,
        }],
      },
      uncommitted: true,
      worktree_state: WorktreeState::Ready,
      ..setup
    },
  );

  let history = history.event(|history| Event::WorktreeRequested {
    request: WorktreeRequest {
      base: Some("qux".into()),
      ..WorktreeRequest::default()
    },
    thread: history.thread,
  });

  let switched = &history.state().threads()[&thread];

  assert_eq!(
    (switched.base.as_deref(), switched.request.base.as_deref()),
    (Some("qux"), Some("qux")),
  );
}

#[test]
fn setup() {
  #[track_caller]
  fn case(
    events: &[fn(ThreadId) -> Event],
    state: &WorktreeState,
    progress: Progress,
    stages: &[(Option<i64>, StageKind, Option<i64>, StageStatus)],
  ) {
    let history = History::default().adds("foo");

    let id = history.thread;

    let mut applied = history.state().clone();

    for (at, event) in (1..).zip(events) {
      applied
        .apply_at(&event(id), Some(Timestamp::from(at)))
        .unwrap();
    }

    let thread = &applied.threads()[&id];

    assert_eq!(
      (&thread.worktree_state, applied.progress(id)),
      (state, progress),
    );

    assert_eq!(
      thread.setup,
      Setup {
        stages: stages
          .iter()
          .cloned()
          .map(|(ended, kind, started, status)| SetupStage {
            ended: ended.map(Timestamp::from),
            kind,
            started: started.map(Timestamp::from),
            status,
          })
          .collect(),
      },
    );
  }

  fn command(command: &str) -> StageKind {
    StageKind::Command {
      command: command.into(),
    }
  }

  fn fetching(thread: ThreadId) -> Event {
    Event::WorktreeProgressed {
      stage: WorktreeStage::Fetching,
      thread,
    }
  }

  fn checking_out(thread: ThreadId) -> Event {
    Event::WorktreeProgressed {
      stage: WorktreeStage::CheckingOut,
      thread,
    }
  }

  fn planned(thread: ThreadId) -> Event {
    Event::WorktreePlanned {
      commands: vec!["foo".into(), "bar".into()],
      thread,
    }
  }

  fn foo(thread: ThreadId) -> Event {
    Event::WorktreeSetup {
      command: "foo".into(),
      thread,
    }
  }

  fn bar(thread: ThreadId) -> Event {
    Event::WorktreeSetup {
      command: "bar".into(),
      thread,
    }
  }

  fn added(thread: ThreadId) -> Event {
    Event::WorktreeAdded {
      base: None,
      branch: None,
      remote: None,
      thread,
    }
  }

  fn failed(thread: ThreadId) -> Event {
    Event::WorktreeFailed {
      message: "baz".into(),
      thread,
    }
  }

  fn cancelled(thread: ThreadId) -> Event {
    Event::WorktreeCancelled { thread }
  }

  fn retried(thread: ThreadId) -> Event {
    Event::WorktreeRetried { thread }
  }

  case(
    &[fetching, checking_out, planned, foo, bar, added],
    &WorktreeState::Ready,
    Progress::Idle,
    &[
      (Some(2), StageKind::Fetch, Some(1), StageStatus::Done),
      (Some(3), StageKind::Checkout, Some(2), StageStatus::Done),
      (Some(5), command("foo"), Some(4), StageStatus::Done),
      (Some(6), command("bar"), Some(5), StageStatus::Done),
    ],
  );

  case(
    &[checking_out, planned, foo, failed],
    &WorktreeState::Failed {
      message: "baz".into(),
    },
    Progress::Failed,
    &[
      (Some(2), StageKind::Checkout, Some(1), StageStatus::Done),
      (Some(4), command("foo"), Some(3), StageStatus::Failed),
      (None, command("bar"), None, StageStatus::Skipped),
    ],
  );

  case(
    &[cancelled],
    &WorktreeState::Cancelled,
    Progress::Stopped,
    &[],
  );

  case(
    &[fetching, checking_out, cancelled],
    &WorktreeState::Cancelled,
    Progress::Stopped,
    &[
      (Some(2), StageKind::Fetch, Some(1), StageStatus::Done),
      (
        Some(3),
        StageKind::Checkout,
        Some(2),
        StageStatus::Cancelled,
      ),
    ],
  );

  case(
    &[fetching, checking_out, fetching],
    &WorktreeState::Adding,
    Progress::Idle,
    &[(None, StageKind::Fetch, Some(3), StageStatus::Running)],
  );

  case(
    &[checking_out, planned, foo, planned],
    &WorktreeState::Setup,
    Progress::Idle,
    &[
      (None, command("foo"), None, StageStatus::Pending),
      (None, command("bar"), None, StageStatus::Pending),
    ],
  );

  case(
    &[foo, bar],
    &WorktreeState::Setup,
    Progress::Idle,
    &[
      (Some(2), command("foo"), Some(1), StageStatus::Done),
      (None, command("bar"), Some(2), StageStatus::Running),
    ],
  );

  case(
    &[checking_out, planned, foo, failed, retried],
    &WorktreeState::Setup,
    Progress::Idle,
    &[],
  );

  case(
    &[checking_out, cancelled, retried, foo, added],
    &WorktreeState::Ready,
    Progress::Idle,
    &[(Some(5), command("foo"), Some(4), StageStatus::Done)],
  );

  let history = History::default().thread("foo");

  history.rejects(
    |history| cancelled(history.thread),
    &format!("thread `{}` has no worktree being added", history.thread),
  );

  history.rejects(
    |history| retried(history.thread),
    &format!("thread `{}` has no failed worktree", history.thread),
  );
}

#[test]
fn check() {
  #[track_caller]
  fn case(history: &History, events: &[Event], expected: Option<&str>) {
    let mut state = history.state().clone();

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

  let history = History::default().thread("foo").session();

  let running = history.clone().runs("foo");

  let session = SessionId::generate();

  let started = Event::SessionStarted {
    capabilities: Capabilities::default(),
    harness: "foo".parse().unwrap(),
    id: session,
    native: None,
    since: None,
    thread: history.thread,
  };

  case(&running, &[requested(&running)], None);

  case(
    &history,
    &[requested(&history)],
    Some(&format!(
      "approval `{}` is pending outside a running run",
      history.approval,
    )),
  );

  case(
    &running,
    &[
      started.clone(),
      Event::RunStarted {
        id: RunId::generate(),
        prompt: "foo".into(),
        session,
      },
    ],
    Some(&format!(
      "thread `{}` has more than one running run",
      history.thread,
    )),
  );

  case(
    &history,
    &[started],
    Some(&format!(
      "thread `{}` has more than one running session",
      history.thread,
    )),
  );

  let at = Timestamp::from(1);

  let resuming =
    running
      .clone()
      .limits(Some(at))
      .event(|history| Event::QueueResuming {
        at,
        thread: history.thread,
      });

  case(
    &resuming,
    &[Event::RunStarted {
      id: RunId::generate(),
      prompt: "foo".into(),
      session: history.session,
    }],
    Some(&format!(
      "thread `{}` is not at a usage limit that resets",
      history.thread,
    )),
  );

  let ended = running.completes("foo");

  for item in [
    Item::Compaction {
      id: "foo".into(),
      state: CompactionState::Running,
    },
    Item::Retry(Retry {
      attempt: 1,
      limit: None,
      reason: "foo".into(),
      state: RetryState::Retrying { wait: None },
    }),
  ] {
    let mut state = ended.state().clone();

    state.runs.get_mut(ended.run).unwrap().transcript = vec![item].into();

    assert_eq!(
      state.check().unwrap_err().to_string(),
      format!("run `{}` ended with an unsettled item", ended.run),
    );
  }
}

#[test]
fn clones() {
  let (clone, other) = (CloneId::generate(), CloneId::generate());

  let started = |id, root: &'static str| {
    move |_: &History| Event::CloneStarted {
      id,
      root: root.into(),
      url: "https://foo/bar".parse().unwrap(),
    }
  };

  let failed = |id| {
    move |_: &History| Event::CloneFailed {
      id,
      message: "baz".into(),
    }
  };

  let finished = |history: &History| Event::CloneFinished {
    id: clone,
    project: history.project,
  };

  let progressed = |_: &History| Event::CloneProgressed {
    id: clone,
    percent: Some(5),
    stage: CloneStage::Receiving,
  };

  let state = |history: &History| {
    history
      .state()
      .clones()
      .values()
      .map(|clone| clone.state.clone())
      .collect::<Vec<CloneState>>()
  };

  let history = History::default().event(started(clone, "/bar"));

  let missing = ProjectId::generate();

  history
    .rejects(
      started(clone, "/baz"),
      &format!("clone `{clone}` already exists"),
    )
    .rejects(started(other, "/foo"), "project already exists at `/foo`")
    .rejects(
      started(other, "/bar"),
      "a repository is already being cloned into `/bar`",
    )
    .rejects(failed(other), &format!("clone `{other}` not found"))
    .rejects(
      |_| Event::CloneFinished {
        id: clone,
        project: missing,
      },
      &format!("project `{missing}` not found"),
    );

  assert_eq!(
    state(&history.clone().event(progressed)),
    [CloneState::Cloning {
      percent: Some(5),
      stage: CloneStage::Receiving,
    }],
  );

  assert_eq!(state(&history.clone().event(finished)), []);

  let history = history.event(failed(clone));

  assert_eq!(
    state(&history),
    [CloneState::Failed {
      message: "baz".into(),
    }],
  );

  history
    .rejects(failed(clone), &format!("clone `{clone}` is not running"))
    .rejects(progressed, &format!("clone `{clone}` is not running"))
    .rejects(finished, &format!("clone `{clone}` is not running"));

  let history = history
    .event(started(other, "/bar"))
    .event(|_| Event::CloneCancelled { id: clone });

  assert_eq!(
    state(&history),
    [CloneState::Cloning {
      percent: None,
      stage: CloneStage::Connecting,
    }],
  );

  history.rejects(
    |_| Event::CloneCancelled { id: clone },
    &format!("clone `{clone}` not found"),
  );
}

#[test]
fn cleanup() {
  let (cleanup, other) = (CleanupId::generate(), CleanupId::generate());

  let started = |id| {
    move |history: &History| Event::CleanupStarted {
      entries: Vec::new(),
      id,
      threads: vec![history.thread],
    }
  };

  let cleaned = |cleanup| {
    move |history: &History| Event::WorktreeCleaned {
      cleanup,
      entry: CleanupEntry {
        outcome: CleanupOutcome::Removed { bytes: 1 },
        path: "/baz".into(),
        thread: history.thread,
      },
    }
  };

  let worktree = |history: &History| {
    history.state().threads()[&history.thread]
      .worktree_state
      .clone()
  };

  let history = History::default().thread("foo").event(started(cleanup));

  let missing = ThreadId::generate();

  history
    .rejects(
      started(other),
      &format!("cleanup `{cleanup}` is still running"),
    )
    .rejects(cleaned(other), &format!("cleanup `{other}` not found"))
    .clone()
    .on(missing)
    .rejects(
      cleaned(cleanup),
      &format!("cleanup `{cleanup}` is not waiting on thread `{missing}`"),
    );

  let history = history.event(cleaned(cleanup));

  assert_eq!(
    history.state().cleanup().unwrap().summary(),
    "1 removed, 0 kept",
  );

  assert_eq!(worktree(&history), WorktreeState::Removed);

  let history = history.event(started(other)).event(readied);

  assert_eq!(worktree(&history), WorktreeState::Ready);
}

#[test]
fn commit() {
  let history = History::default().thread("foo");

  let thread = history.thread;

  let other = ThreadId::generate();

  let history = history.event(|history| Event::ThreadCreated {
    id: other,
    parent: Some(thread),
    pending: false,
    project: history.project,
    title: "qux".into(),
    worktree: history.state().threads()[&thread].worktree.clone(),
  });

  let changed = |thread| Event::WorktreeChanged {
    files: Vec::new(),
    thread,
    uncommitted: true,
  };

  let committing = Event::WorktreeCommitting {
    message: None,
    publish: Publish::PullRequest,
    thread,
  };

  let commit = |history: &History| {
    history.state().threads()[&thread].commit.clone().unwrap()
  };

  let history =
    history.events([changed(thread), changed(other), committing.clone()]);

  assert_eq!(
    commit(&history),
    CommitState::Committing {
      phase: CommitPhase::Queued,
    },
  );

  let history = history.event(|_| Event::WorktreeCommitPhase {
    phase: CommitPhase::Opening,
    thread,
  });

  assert_eq!(
    commit(&history),
    CommitState::Committing {
      phase: CommitPhase::Opening,
    },
  );

  let pull_request = PullRequest {
    number: 1,
    status: None,
    title: "foo".into(),
    url: "bar".into(),
  };

  let status = PullRequestStatus {
    checks: Checks {
      failing: 1,
      passing: 2,
      pending: 3,
    },
    review: Some(ReviewDecision::Approved),
    state: PullRequestState::Merged,
  };

  let checked = Event::PullRequestChanged { status, thread };

  history.rejects(
    |_| checked.clone(),
    &format!("thread `{thread}` has no pull request"),
  );

  let history = history.events([
    Event::WorktreeCommitted {
      commit: "bar".into(),
      pushed: true,
      thread,
    },
    Event::PullRequestOpened {
      pull_request: pull_request.clone(),
      thread,
    },
  ]);

  assert!(pull_request.watched());

  assert_eq!(
    history.state().threads()[&thread].pull_request,
    Some(pull_request.clone()),
  );

  let history = history.event(|_| checked.clone());

  let pull_request = PullRequest {
    status: Some(status),
    ..pull_request
  };

  assert!(!pull_request.watched());

  assert_eq!(
    history.state().threads()[&thread].pull_request,
    Some(pull_request),
  );

  assert_eq!(
    commit(&history),
    CommitState::Committed {
      commit: "bar".into(),
      pushed: true,
    },
  );

  assert_eq!(
    history
      .state()
      .threads()
      .values()
      .map(|thread| thread.uncommitted)
      .collect::<Vec<bool>>(),
    [false, false],
  );

  let history = history.events([
    changed(other),
    committing,
    Event::WorktreeCommitFailed {
      commit: Some("qux".into()),
      message: "baz".into(),
      thread,
    },
  ]);

  assert!(!history.state().threads()[&other].uncommitted);

  assert_eq!(
    commit(&history),
    CommitState::Failed {
      message: "baz".into(),
    },
  );

  let upstream = Some(Upstream {
    ahead: 1,
    behind: 2,
  });

  let history = history.events([
    changed(thread),
    Event::UpstreamChanged { thread, upstream },
    Event::WorktreeSyncing {
      sync: SyncKind::Push,
      thread,
    },
  ]);

  assert_eq!(
    commit(&history),
    CommitState::Committing {
      phase: CommitPhase::Queued,
    },
  );

  let history = history.event(|_| Event::WorktreeSynced {
    commit: "foo".into(),
    pushed: true,
    thread,
  });

  assert_eq!(
    commit(&history),
    CommitState::Committed {
      commit: "foo".into(),
      pushed: true,
    },
  );

  assert!(history.state().threads()[&thread].uncommitted);

  assert_eq!(history.state().threads()[&thread].upstream, upstream);
}

#[test]
fn errors() {
  fn committing(history: &History) -> Event {
    Event::WorktreeCommitting {
      message: Some("foo".into()),
      publish: Publish::Commit,
      thread: history.thread,
    }
  }

  fn created(history: &History) -> Event {
    Event::ThreadCreated {
      id: history.thread,
      parent: None,
      pending: false,
      project: history.project,
      title: "foo".into(),
      worktree: "/foo".into(),
    }
  }

  fn deleted(history: &History) -> Event {
    Event::ThreadDeleted { id: history.thread }
  }

  fn diffed(history: &History) -> Event {
    Event::RunDiffed {
      checkpoint: "foo".into(),
      files: Vec::new(),
      id: history.run,
    }
  }

  fn failed(history: &History) -> Event {
    Event::RunFailed {
      id: history.run,
      message: "foo".into(),
      transcript: Transcript::default(),
    }
  }

  fn forked(history: &History) -> Event {
    Event::ThreadForked {
      id: history.thread,
      maker: None,
      run: history.run,
    }
  }

  fn opened(history: &History) -> Event {
    Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: "foo".parse().unwrap(),
      id: history.session,
      native: None,
      since: None,
      thread: history.thread,
    }
  }

  fn queued(history: &History) -> Event {
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id: history.run,
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread: history.thread,
    }
  }

  fn removed(history: &History) -> Event {
    Event::ProjectRemoved {
      id: history.project,
    }
  }

  fn started(history: &History) -> Event {
    Event::RunStarted {
      id: history.run,
      prompt: "foo".into(),
      session: history.session,
    }
  }

  fn triggered(history: &History) -> Event {
    Event::AutomationTriggered {
      id: history.automation,
      next: None,
      run: history.run,
      thread: history.thread,
    }
  }

  fn unread(history: &History) -> Event {
    Event::ThreadUnread { id: history.thread }
  }

  let automated = |title: &'static str, prompt: &'static str, threaded| {
    move |history: &History| Event::AutomationCreated {
      id: history.automation,
      next: None,
      spec: AutomationSpec {
        prompt: prompt.into(),
        ..history.spec(title)
      },
      thread: if threaded { Some(history.thread) } else { None },
    }
  };

  let checkpointed = |history: &History| Event::RunCheckpointed {
    checkpoint: "foo".into(),
    id: history.run,
  };

  let project = |id: ProjectId, root: &'static str| {
    move |_: &History| Event::ProjectCreated {
      id,
      name: "foo".into(),
      root: root.into(),
    }
  };

  let renamed = |title: &'static str| {
    move |history: &History| Event::ThreadRenamed {
      id: history.thread,
      title: title.into(),
    }
  };

  let reprobe = |scope: Scope, value: Option<SettingValue>| {
    move |_: &History| Event::SettingChanged {
      key: SettingKey::Reprobe,
      scope,
      value,
    }
  };

  let titled = |title: &'static str| {
    move |history: &History| Event::ThreadTitled {
      id: history.thread,
      title: title.into(),
    }
  };

  let unpinned =
    |history: &History| Event::ThreadUnpinned { id: history.thread };

  let empty = History::default();

  let History {
    approval,
    automation,
    project: id,
    run,
    session,
    thread,
    ..
  } = empty;

  empty
    .rejects(
      project(id, "/foo"),
      &format!("project `{id}` already exists"),
    )
    .rejects(
      project(ProjectId::generate(), "/foo"),
      "project already exists at `/foo`",
    )
    .rejects(
      reprobe(Scope::Project(id), None),
      &format!(
        "setting `harness.reprobe` cannot be set in scope `project:{id}`"
      ),
    )
    .rejects(
      reprobe(Scope::Global, Some("foo".into())),
      "setting `harness.reprobe` must be a whole number of minutes from 1, \
      not `foo`",
    )
    .rejects(completed, &format!("run `{run}` not found"))
    .rejects(resolved, &format!("approval `{approval}` not found"))
    .rejects(requested, &format!("session `{session}` not found"))
    .rejects(ended, &format!("session `{session}` not found"))
    .rejects(opened, &format!("thread `{thread}` not found"))
    .rejects(renamed("foo"), &format!("thread `{thread}` not found"))
    .rejects(titled("foo"), &format!("thread `{thread}` not found"))
    .rejects(unpinned, &format!("thread `{thread}` not found"))
    .rejects(deleted, &format!("thread `{thread}` not found"))
    .rejects(
      automated(" ", "foo", false),
      &format!("automation `{automation}` title is empty"),
    )
    .rejects(
      automated("foo", " ", false),
      &format!("automation `{automation}` prompt is empty"),
    )
    .rejects(
      automated("foo", "foo", true),
      &format!("thread `{thread}` not found"),
    )
    .rejects(paused, &format!("automation `{automation}` not found"))
    .rejects(
      |history| Event::AutomationUpdated {
        id: automation,
        next: None,
        spec: history.spec("foo"),
      },
      &format!("automation `{automation}` not found"),
    )
    .rejects(
      |_| Event::AutomationDeleted { id: automation },
      &format!("automation `{automation}` not found"),
    )
    .rejects(suggested("foo"), &format!("run `{run}` not found"))
    .rejects(summarized(0, "foo"), &format!("run `{run}` not found"));

  let gone = empty.clone().event(removed);

  gone
    .rejects(removed, &format!("project `{id}` not found"))
    .rejects(created, &format!("project `{id}` not found"))
    .rejects(
      |_| Event::SettingChanged {
        key: SettingKey::Harness,
        scope: Scope::Project(id),
        value: None,
      },
      &format!("project `{id}` not found"),
    )
    .rejects(
      automated("foo", "foo", false),
      &format!("project `{id}` not found"),
    );

  let scratch = |id: ProjectId, root: &'static str| {
    move |_: &History| Event::ScratchCreated {
      id,
      root: root.into(),
    }
  };

  let scratched = gone.event(scratch(id, "/foo"));

  scratched.rejects(
    scratch(ProjectId::generate(), "/bar"),
    &format!("scratch project `{id}` already exists"),
  );

  let automatic = empty.clone().automates("foo");

  let automation = automatic.automation;

  automatic
    .rejects(
      removed,
      &format!("project `{id}` still has threads or automations"),
    )
    .rejects(
      automated("foo", "foo", false),
      &format!("automation `{automation}` already exists"),
    )
    .rejects(
      |_| Event::AutomationResumed {
        id: automation,
        next: None,
      },
      &format!("automation `{automation}` is not paused"),
    )
    .rejects(
      |history| Event::AutomationThreaded {
        id: automation,
        thread: history.thread,
      },
      &format!("thread `{thread}` not found"),
    );

  let stopped = automatic.event(paused);

  stopped.rejects(
    paused,
    &format!("automation `{automation}` is already paused"),
  );

  let idle = empty.thread("foo");

  let (automation, thread) = (idle.automation, idle.thread);

  idle
    .rejects(
      removed,
      &format!("project `{id}` still has threads or automations"),
    )
    .rejects(
      |_| Event::ThreadReopened { id: thread },
      &format!("thread `{thread}` is open"),
    )
    .rejects(created, &format!("thread `{thread}` already exists"))
    .rejects(renamed(" "), &format!("thread `{thread}` title is empty"))
    .rejects(titled(" "), &format!("thread `{thread}` title is empty"))
    .rejects(
      |_| Event::ThreadUnarchived { id: thread },
      &format!("thread `{thread}` is not archived"),
    )
    .rejects(
      |_| Event::ThreadWoke { id: thread },
      &format!("thread `{thread}` is not snoozed"),
    )
    .rejects(unpinned, &format!("thread `{thread}` is not pinned"))
    .rejects(
      |_| Event::WorktreeCommitFailed {
        commit: None,
        message: "foo".into(),
        thread,
      },
      &format!("thread `{thread}` has no commit in progress"),
    );

  let again = |event: fn(&History) -> Event, expected: &str| {
    idle
      .clone()
      .event(event)
      .rejects(event, &format!("thread `{thread}` {expected}"));
  };

  again(archived, "is already archived");

  again(closed, "is closed");

  again(committing, "already has a commit in progress");

  again(halted, "queue is already paused");

  again(pinned, "is already pinned");

  idle
    .clone()
    .rejects(unread, &format!("thread `{thread}` is already unread"));

  idle
    .clone()
    .event(renamed("foo"))
    .rejects(titled("bar"), &format!("thread `{thread}` was renamed"));

  idle
    .clone()
    .event(closed)
    .rejects(opened, &format!("thread `{thread}` is closed"))
    .rejects(pinned, &format!("thread `{thread}` is closed"))
    .rejects(
      |history| {
        let configure = Command::Configure {
          option: "foo".into(),
          thread,
          value: "bar".into(),
        };

        history.state().decide(&configure).unwrap().unwrap()
      },
      &format!("thread `{thread}` is closed"),
    )
    .rejects(
      |_| Event::ThreadSnoozed {
        id: thread,
        until: Timestamp::from(1),
      },
      &format!("thread `{thread}` is closed"),
    )
    .rejects(
      automated("foo", "foo", true),
      &format!("thread `{thread}` is closed"),
    );

  let abroad = idle.clone().project("bar");

  abroad.rejects(
    automated("foo", "foo", true),
    &format!("thread `{thread}` is not in project `{}`", abroad.project),
  );

  let pending = idle.clone().adds("bar");

  pending.rejects(
    committing,
    &format!("thread `{}` has no ready worktree", pending.thread),
  );

  let waiting = idle.clone().queues("foo");

  let run = waiting.run;

  waiting
    .rejects(queued, &format!("run `{run}` already exists"))
    .rejects(
      archived,
      &format!("thread `{thread}` has a queued or running run"),
    )
    .rejects(
      deleted,
      &format!("thread `{thread}` has a queued or running run"),
    )
    .rejects(
      rewound,
      &format!("thread `{thread}` has a queued or running run"),
    )
    .rejects(triggered, &format!("automation `{automation}` not found"));

  waiting
    .clone()
    .thread("bar")
    .automates("foo")
    .rejects(forked, &format!("run `{run}` is not finished"))
    .rejects(triggered, &format!("run `{run}` not found"));

  let dropped = waiting.event(cancelled);

  dropped
    .rejects(cancelled, &format!("run `{run}` is not queued"))
    .rejects(failed, &format!("run `{run}` already finished"))
    .rejects(
      forked,
      &format!("thread `{thread}` already has a conversation"),
    );

  dropped
    .clone()
    .event(closed)
    .rejects(rewound, &format!("thread `{thread}` is closed"));

  let beside = dropped.thread("bar");

  beside.rejects(rewound, &format!("run `{run}` not found"));

  let missing = ThreadId::generate();

  beside.rejects(
    |history| Event::ThreadForked {
      id: history.thread,
      maker: Some(missing),
      run,
    },
    &format!("thread `{missing}` not found"),
  );

  let fork = beside.event(forked);

  fork.rejects(
    forked,
    &format!("thread `{}` already has a conversation", fork.thread),
  );

  let live = idle.clone().session();

  let session = live.session;

  live
    .rejects(opened, &format!("session `{session}` already exists"))
    .rejects(closed, &format!("thread `{thread}` has running sessions"))
    .rejects(deleted, &format!("thread `{thread}` has running sessions"));

  live
    .clone()
    .event(ended)
    .rejects(ended, &format!("session `{session}` already ended"))
    .rejects(requested, &format!("session `{session}` already ended"));

  let elsewhere = live.clone().thread("bar").queues("foo");

  elsewhere.rejects(
    started,
    &format!(
      "session `{session}` does not belong to thread `{}`",
      elsewhere.thread,
    ),
  );

  let compared = live
    .clone()
    .queues("foo")
    .event(checkpointed)
    .starts()
    .event(diffed);

  compared.rejects(
    diffed,
    &format!("run `{}` already has an end checkpoint", compared.run),
  );

  let busy = live.runs("foo");

  let run = busy.run;

  busy
    .rejects(checkpointed, &format!("run `{run}` is not queued"))
    .rejects(edited, &format!("run `{run}` is not queued"))
    .rejects(diffed, &format!("run `{run}` has no checkpoint"))
    .rejects(
      suggested("foo"),
      &format!("run `{run}` takes no suggestion"),
    )
    .rejects(
      summarized(0, " "),
      &format!("summary of run `{run}` must have 1 to 60 characters"),
    )
    .rejects(
      summarized(0, &"a".repeat(Run::SUMMARY_LEN + 1)),
      &format!("summary of run `{run}` must have 1 to 60 characters"),
    )
    .clone()
    .queues("foo")
    .rejects(started, &format!("session `{session}` has a running run"));

  let working = busy.clone().event(updated(0, tool()));

  working.rejects(
    summarized(0, "foo"),
    &format!("run `{run}` has no finished group of steps at item 0"),
  );

  working
    .event(updated(1, tool()))
    .event(updated(2, Item::Message { text: "foo".into() }))
    .rejects(
      summarized(1, "foo"),
      &format!("run `{run}` has no finished group of steps at item 1"),
    );

  busy
    .clone()
    .completes("foo")
    .rejects(
      suggested(" "),
      &format!("suggestion after run `{run}` must have 1 to 120 characters"),
    )
    .rejects(
      suggested(&"a".repeat(Run::SUGGESTION_LEN + 1)),
      &format!("suggestion after run `{run}` must have 1 to 120 characters"),
    )
    .rejects(started, &format!("run `{run}` already exists"))
    .rejects(failed, &format!("run `{run}` already finished"));

  let asking = busy.asks();

  let approval = asking.approval;

  asking
    .rejects(requested, &format!("approval `{approval}` already exists"))
    .rejects(
      |_| Event::ApprovalResolved {
        id: approval,
        response: ApprovalResponse::Selected {
          option: "bar".into(),
        },
      },
      &format!("approval `{approval}` has no option `bar`"),
    );

  asking
    .clone()
    .event(resolved)
    .rejects(resolved, &format!("approval `{approval}` already resolved"));

  asking
    .event(|_| Event::ApprovalExpired {
      id: approval,
      reason: "foo".into(),
    })
    .rejects(resolved, &format!("approval `{approval}` expired"));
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

  let history = History::default();

  let id = history.project;

  let history = history.project("bar");

  let other = history.project;

  let (global, project) = (Scope::Global, Scope::Project(id));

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

  let defaults = [
    (&harness, "claude-code", None),
    (&reprobe, "5", None),
    (&SettingKey::BranchPrefix, "mikage", None),
    (&SettingKey::SettleInactive, "7", None),
    (&SettingKey::StartFromRemote, "true", None),
    (&SettingKey::Suggestions, "true", None),
    (&summaries, "true", None),
    (&titles, "true", None),
    (&merged, "false", None),
    (&unchanged, "false", None),
    (&keep, "uncommitted", None),
    (&SettingKey::KeepAwake, "true", None),
    (&SettingKey::DeleteLogs, "30", None),
  ];

  let resolved = |changed: &[(&SettingKey, &str, Option<Scope>)]| {
    defaults
      .iter()
      .chain(changed)
      .map(|(key, value, source)| {
        (
          (*key).clone(),
          Resolved {
            source: *source,
            value: key.value(value),
          },
        )
      })
      .collect::<BTreeMap<SettingKey, Resolved>>()
  };

  let mut state = history.state().clone();

  let settings = state.settings();

  assert_eq!(settings.harness(Some(id)), "claude-code".parse().unwrap());

  assert_eq!(settings.config(Some(id), &foo), BTreeMap::new());

  assert_eq!(settings.reprobe(), Duration::from_mins(5));

  assert!(settings.summaries(Some(id)));

  assert!(settings.titles(Some(id)));

  assert_eq!(settings.text_harness(Some(id)), None);

  assert_eq!(settings.text_model(Some(id), &foo), None);

  assert_eq!(settings.resolve(project, &foo_baz), None);

  assert_eq!(settings.resolved(project), resolved(&[]));

  change(&mut state, global, &harness, "foo");

  change(&mut state, global, &foo_baz, "a");

  change(&mut state, global, &foo_qux, "b");

  change(&mut state, global, &bar_baz, "c");

  change(&mut state, project, &harness, "bar");

  change(&mut state, project, &foo_qux, "d");

  change(&mut state, global, &reprobe, "2");

  let settings = state.settings();

  assert_eq!(settings.harness(None), foo);

  assert_eq!(settings.harness(Some(id)), bar);

  assert_eq!(settings.harness(Some(other)), foo);

  assert_eq!(
    settings.config(Some(id), &foo),
    [("baz".into(), "a".into()), ("qux".into(), "d".into())].into(),
  );

  assert_eq!(
    settings.config(Some(other), &foo),
    [("baz".into(), "a".into()), ("qux".into(), "b".into())].into(),
  );

  assert_eq!(
    settings.config(Some(id), &bar),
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

  assert!(!settings.titles(Some(id)));

  assert!(!settings.summaries(Some(id)));

  assert!(settings.summaries(None));

  assert_eq!(settings.text_harness(None), None);

  assert_eq!(settings.text_harness(Some(id)), Some(foo.clone()));

  assert_eq!(settings.text_model(None, &foo), None);

  assert_eq!(settings.text_model(Some(id), &foo), Some("baz".into()),);

  assert_eq!(settings.text_model(Some(id), &bar), None);
}

#[test]
fn rules() {
  #[track_caller]
  fn case(changes: &[(Scope, SettingKey, &str)], expected: Option<Rules>) {
    let history = changes.iter().fold(
      History::default(),
      |history, (scope, key, value)| {
        history.event(|history| Event::SettingChanged {
          key: key.clone(),
          scope: match scope {
            Scope::Global => Scope::Global,
            Scope::Project(_) => Scope::Project(history.project),
          },
          value: Some(key.value(value)),
        })
      },
    );

    assert_eq!(
      history.state().settings().rules(Some(history.project)),
      expected,
    );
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

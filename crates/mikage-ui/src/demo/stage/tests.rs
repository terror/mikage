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
fn replies() {
  #[track_caller]
  fn case(
    command: impl FnOnce(&mut Stage, ThreadId) -> Command,
    expected: &str,
  ) {
    let (mut stage, receiver, thread) = seeded();

    let command = command(&mut stage, thread);

    receiver.try_iter().count();

    let model = stage.model.clone();

    stage.handle(Request::Command(command.clone()));

    let replies = receiver
      .try_iter()
      .map(|message| match message {
        Message::Reply { command, result } => (command, result),
        _ => panic!("the demo sent something other than a reply"),
      })
      .collect::<Vec<(Command, Result<Response, String>)>>();

    assert_eq!(replies, [(command, Err(expected.into()))]);

    assert_eq!(stage.model, model);
  }

  let codex = "codex".parse::<HarnessName>().unwrap();

  let thread = ThreadId::generate();

  let missing = format!("thread `{thread}` not found");

  case(
    |_, _| Command::CloneProject {
      root: "/foo".into(),
      url: "/bar".parse().unwrap(),
    },
    "`/bar` cannot be cloned: only https, ssh and git URLs are allowed",
  );

  case(
    |_, _| Command::ConfigureSettings {
      changes: [SettingValue::Bool(false), SettingValue::Text("foo".into())]
        .map(|value| mikage_protocol::Change {
          key: SettingKey::Enabled {
            harness: codex.clone(),
          },
          scope: mikage_protocol::Scope::Global,
          value: Some(value),
        })
        .into(),
    },
    "setting `harness.codex.enabled` must be true or false, not `foo`",
  );

  case(|_, _| Command::Harnesses, "not available in the demo");

  case(
    |stage, thread| {
      send(stage, thread);

      Command::Pull { thread }
    },
    "A run is queued or running in this worktree. Pull when it finishes.",
  );

  case(|_, _| Command::Resume { thread }, &missing);

  case(
    |stage, thread| {
      send(stage, thread);

      Command::SwitchBranch {
        branch: "foo".parse().unwrap(),
        thread,
      }
    },
    "A run is queued or running in this worktree. Switch branches when it \
     finishes.",
  );

  case(
    |_, _| Command::SwitchBranch {
      branch: "foo".parse().unwrap(),
      thread,
    },
    &missing,
  );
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
fn run_automation() {
  let (mut stage, receiver, _) = seeded();

  let automation = *stage.model.automations().keys().next().unwrap();

  for _ in 0..2 {
    stage.handle(Request::Command(Command::RunAutomation { automation }));
  }

  let runs = receiver
    .try_iter()
    .filter_map(|message| match message {
      Message::Reply {
        result: Ok(Response::AutomationTriggered { run, .. }),
        ..
      } => Some(run),
      _ => None,
    })
    .map(|run| stage.model.runs()[&run].state.clone())
    .collect::<Vec<RunState>>();

  assert_eq!(runs, [RunState::Running, RunState::Queued]);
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
    [queued[1], last, ended].map(|run| stage.model.runs()[&run].state.clone()),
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

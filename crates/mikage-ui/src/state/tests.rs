use {
  super::{review_comment::tests::comment, *},
  indoc::{formatdoc, indoc},
  mikage_protocol::{AgentEvent, Item, Record, Tail, Timestamp, Update},
  rune::{ClipboardContent, FileDialogError, FileDialogs},
  rune_update::{
    model::{Payload, StagePhase},
    platform::{Report, StageStep},
    store::StoreData,
    trust::{SequenceState, public_key_from_secret},
  },
  std::{
    assert_matches,
    io::{PipeReader, Read, Write},
    sync::atomic::{self, AtomicBool},
  },
  tempfile::TempDir,
};

struct Foo;

impl Remote for Foo {
  fn address(&self) -> String {
    "foo".into()
  }

  fn request(&self, _: Request, _: Outbox) {}
}

struct Served {
  manifest: Manifest,
  payload: Mutex<Option<PipeReader>>,
}

impl transport::Transport for Served {
  fn get(
    &self,
    request: &HttpRequest,
  ) -> std::result::Result<HttpResponse, TransportError> {
    if request.url == Manifest::FEED {
      return transport::Transport::get(&self.manifest, request);
    }

    let body = match self.payload.lock().unwrap().take() {
      Some(pipe) => Box::new(pipe) as Box<dyn Read + Send>,
      None => Box::new(io::Cursor::new(Manifest::PAYLOAD)),
    };

    Ok(HttpResponse {
      body,
      headers: Vec::new(),
      status: 200,
    })
  }
}

struct Staging {
  directory: TempDir,
  engine: Arc<UpdateEngine>,
  found: Mutex<Option<Payload>>,
  installed: Arc<AtomicBool>,
}

impl Platform for Staging {
  fn check(
    &self,
  ) -> std::result::Result<Option<rune_update::machine::Target>, String> {
    let outcome = self
      .engine
      .check_feed_required(
        TargetPlatform {
          arch: TargetArch::Aarch64,
          install: InstallKind::MacosApp,
          os: TargetOs::Macos,
        },
        &[],
      )
      .map_err(|error| error.to_string())?;

    let FeedOutcome::Available(candidate) = outcome else {
      return Ok(None);
    };

    *self.found.lock().unwrap() = candidate.offer.payload.clone();

    Ok(Some(rune_update::machine::Target::Restart(
      candidate.offer.version.clone(),
    )))
  }

  fn install(&self) -> std::result::Result<(), String> {
    if self.installed.swap(true, atomic::Ordering::Relaxed) {
      return Err("foo".into());
    }

    Ok(())
  }

  fn install_on_quit(&self) {
    self.installed.store(true, atomic::Ordering::Relaxed);
  }

  fn stage(&self, report: Report<'_>) -> std::result::Result<(), String> {
    let payload = self.found.lock().unwrap().clone().unwrap();

    self
      .engine
      .download_verified_payload(
        &payload,
        self.directory.path(),
        "foo",
        |phase| {
          if let StagePhase::Downloading {
            downloaded,
            total: Some(total),
          } = phase
          {
            report(StageStep::Downloading { delta: false }, downloaded, total);
          }
        },
      )
      .map(|_| ())
      .map_err(|error| error.to_string())
  }

  fn supports_install_on_quit(&self) -> bool {
    true
  }

  fn version(&self) -> &str {
    &self.engine.config().current_version
  }
}

impl State {
  pub(crate) fn deliver(&mut self, event: Event) {
    self.receive(
      Message::Notification(Notification::Event(Record {
        at: None,
        event,
        sequence: 1,
      })),
      0,
    );
  }
}

pub(crate) fn turned(
  state: &mut State,
  turns: &[&[&str]],
) -> (ThreadId, Vec<RunId>) {
  let project = ProjectId::generate();

  let thread = ThreadId::generate();

  let session = SessionId::generate();

  let runs = turns
    .iter()
    .map(|_| RunId::generate())
    .collect::<Vec<RunId>>();

  let events = [
    Event::ProjectCreated {
      id: project,
      name: "foo".into(),
      root: "/foo".into(),
    },
    Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: false,
      project,
      title: "bar".into(),
      worktree: "/foo/bar".into(),
    },
    Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: "foo".parse().unwrap(),
      id: session,
      native: None,
      since: None,
      thread,
    },
  ]
  .into_iter()
  .chain(runs.iter().zip(turns).flat_map(|(run, files)| {
    [
      Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: *run,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread,
      },
      Event::RunCheckpointed {
        checkpoint: "foo".into(),
        id: *run,
      },
      Event::RunStarted {
        id: *run,
        prompt: "foo".into(),
        session,
      },
      Event::ItemUpdated {
        index: 0,
        item: Item::ToolCall {
          detail: ToolDetail {
            content: vec![ToolContent::Diff {
              new: "foo".into(),
              old: None,
              path: "/foo/bar/baz".into(),
            }],
            kind: ToolKind::Edit,
            ..ToolDetail::default()
          },
          id: "foo".into(),
          status: ToolCallStatus::Completed,
          title: "bar".into(),
        },
        run: *run,
      },
      Event::RunDiffed {
        checkpoint: "bar".into(),
        files: files
          .iter()
          .map(|path| FileChange {
            additions: 1,
            deletions: 0,
            path: (*path).into(),
          })
          .collect(),
        id: *run,
      },
      Event::RunCompleted {
        id: *run,
        stop_reason: StopReason::EndTurn,
        transcript: Transcript::default(),
      },
    ]
  }))
  .collect::<Vec<Event>>();

  for event in events {
    state.model.apply(&event).unwrap();
  }

  state.selection = Selection::Thread(thread);

  (thread, runs)
}

#[test]
fn cursor() {
  let mut state = State::new();

  scene::demo(&mut state);

  state.select(Selection::Inbox);

  let older = state.attended().unwrap();

  let (approval, _) = state.pending(older).unwrap();

  let (newer, session) = state
    .model
    .sessions()
    .iter()
    .filter(|(_, session)| session.thread > older)
    .filter(|(id, _)| state.model.session_run(**id).is_some())
    .map(|(id, session)| (session.thread, *id))
    .next_back()
    .unwrap();

  let mut receive = |event| {
    state.deliver(event);

    state.attended()
  };

  assert_eq!(
    receive(Event::ApprovalRequested {
      detail: ToolDetail::default(),
      id: ApprovalId::generate(),
      input: false,
      options: Vec::new(),
      session,
      title: "foo".into(),
    }),
    Some(older),
  );

  assert_eq!(
    receive(Event::ApprovalExpired {
      id: approval,
      reason: "foo".into(),
    }),
    Some(newer),
  );
}

#[test]
fn diff_source() {
  let mut state = State::new();

  let (thread, runs) = turned(&mut state, &[&["foo"], &["bar"]]);

  let recording = Recording::new(&mut state);

  state.diff.expanded.insert("bar".into());

  let turn = |run| {
    Request::Command(Command::Diff {
      options: DiffOptions {
        base: None,
        ignore_whitespace: true,
        scope: DiffScope::Turn { run },
      },
      thread,
    })
  };

  state.open_diff(Scope::Latest, None);

  assert_eq!(state.preferences.inspector, Visibility::Shown);

  assert!(state.diff.loading(thread));

  state.open_diff(
    Scope::Turn {
      run: RunId::generate(),
    },
    None,
  );

  assert_eq!(state.diff_scope(thread), Scope::Latest);

  state.open_diff(Scope::Turn { run: runs[0] }, Some("foo".into()));

  assert_eq!(state.diff.expanded, ["foo".to_owned()].into());

  state.open_diff(
    Scope::Tool {
      index: 0,
      run: runs[0],
    },
    None,
  );

  assert_eq!(
    state
      .diff
      .state
      .files()
      .iter()
      .map(rune_kit::diff::FileDiff::path)
      .collect::<Vec<&str>>(),
    ["baz"],
  );

  assert!(!state.diff.collapsed());

  state.open_diff(
    Scope::Tool {
      index: 1,
      run: runs[0],
    },
    None,
  );

  assert_eq!(state.diff_scope(thread), Scope::Changes);

  state.open_diff(Scope::Latest, None);

  let run = RunId::generate();

  for event in [
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id: run,
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread,
    },
    Event::RunCheckpointed {
      checkpoint: "foo".into(),
      id: run,
    },
    Event::RunStarted {
      id: run,
      prompt: "foo".into(),
      session: state.model.runs()[&runs[0]].session.unwrap(),
    },
  ] {
    state.model.apply(&event).unwrap();
  }

  state.deliver(Event::RunDiffed {
    checkpoint: "bar".into(),
    files: Vec::new(),
    id: run,
  });

  state
    .model
    .apply(&Event::RunCompleted {
      id: run,
      stop_reason: StopReason::EndTurn,
      transcript: Transcript::default(),
    })
    .unwrap();

  state.deliver(Event::ThreadRewound {
    run: runs[1],
    thread,
  });

  state.preferences.pick(thread, Scope::Changes);

  state.preferences.inspector = Visibility::Hidden;

  state.deliver(Event::ThreadRewound {
    run: runs[0],
    thread,
  });

  let view = |run| Request::Command(Command::ViewThread { run, thread });

  recording.requests([
    turn(runs[1]),
    turn(runs[1]),
    turn(runs[0]),
    Request::Command(Command::Diff {
      options: DiffOptions {
        base: None,
        ignore_whitespace: true,
        scope: DiffScope::Changes,
      },
      thread,
    }),
    turn(runs[1]),
    view(runs[1]),
    turn(run),
    view(run),
    turn(runs[0]),
  ]);

  state.preferences.pick(thread, Scope::Latest);

  assert_eq!(state.source(thread), Source::NoTurns);
}

#[test]
fn turn_of() {
  #[track_caller]
  fn case(state: &State, url: &str, expected: Option<(RunId, &str)>) {
    assert_eq!(
      state.turn_of(url),
      expected.map(|(run, path)| (run, path.to_owned())),
    );
  }

  let mut state = State::new();

  let (_, runs) = turned(
    &mut state,
    &[
      &["foo/bar.rs", "baz.rs"],
      &["qux/bar.rs"],
      &["foo/baz.rs", "qux/baz.rs"],
    ],
  );

  case(&state, "/foo/bar/foo/bar.rs", Some((runs[0], "foo/bar.rs")));

  case(&state, "qux/bar.rs:3", Some((runs[1], "qux/bar.rs")));

  case(&state, "bar.rs", Some((runs[1], "qux/bar.rs")));

  case(&state, "baz.rs", None);

  case(&state, "/foo/bar.rs", None);

  case(&state, "https://foo", None);
}

#[test]
fn completions() {
  let mut state = State::new();

  scene::slash(&mut state);

  state.preferences.details = Visibility::Hidden;

  let names = |state: &State| {
    state.completions(state.selection).map(|completions| {
      completions
        .into_iter()
        .map(|completion| completion.name().to_owned())
        .collect::<Vec<String>>()
    })
  };

  assert_eq!(
    names(&state),
    Some(vec!["review".into(), "release-notes".into()]),
  );

  state.composed_mut().text = TextEdit::new("/zzz");

  assert_eq!(names(&state), Some(Vec::new()));

  state.composed_mut().text = TextEdit::new("/review foo");

  assert_eq!(names(&state), None);

  state.composed_mut().text = TextEdit::new("review");

  assert_eq!(names(&state), None);

  state.composed_mut().text = TextEdit::new("/");

  state.dismissed = Some((state.selection, "/".into()));

  assert_eq!(names(&state), None);

  state.composed_mut().text = TextEdit::new("/re");

  assert!(state.complete(state.selection, 1, &mut Tx::default()));

  assert_eq!(state.composed().text.text, "/release-notes ");

  state.files.insert(
    state.scope().unwrap(),
    Listing::Ready(vec![
      "bar/foo.rs".into(),
      "foo/bar.rs".into(),
      "baz".into(),
    ]),
  );

  state.composed_mut().text = TextEdit::new("see @");

  assert_eq!(
    names(&state),
    Some(vec!["bar/foo.rs".into(), "foo/bar.rs".into(), "baz".into()]),
  );

  state.composed_mut().text = TextEdit::new("see @ba");

  assert_eq!(
    names(&state),
    Some(vec!["foo/bar.rs".into(), "baz".into(), "bar/foo.rs".into()]),
  );

  state.composed_mut().text = TextEdit::new("see @ba ");

  assert_eq!(names(&state), None);

  state.composed_mut().text = TextEdit::new("see @ba");

  assert!(state.complete(state.selection, 2, &mut Tx::default()));

  assert_eq!(state.composed().text.text, "see @bar/foo.rs ");

  assert!(!state.complete(state.selection, 0, &mut Tx::default()));

  let session = state
    .model
    .live_sessions(state.thread().unwrap())
    .next()
    .unwrap()
    .0;

  state
    .model
    .apply(&Event::SessionCommands {
      commands: ["clear", "fork", "model"]
        .into_iter()
        .map(|name| SlashCommand {
          description: "foo".into(),
          hint: None,
          name: name.into(),
        })
        .collect(),
      id: session,
    })
    .unwrap();

  state.composed_mut().text = TextEdit::new("/");

  state.dismissed = None;

  assert_eq!(
    names(&state),
    Some(vec![
      "model".into(),
      "side".into(),
      "btw".into(),
      "fork".into(),
      "clear".into(),
      "model".into(),
    ]),
  );

  state.composed_mut().text = TextEdit::new("/cl");

  assert_eq!(
    state.completions(state.selection),
    Some(vec![Completion::Builtin(Builtin::Clear)]),
  );

  assert!(state.complete(state.selection, 0, &mut Tx::default()));

  assert!(state.fresh(state.selection));

  assert_eq!(state.composed().text.text, "");

  let recording = Recording::new(&mut state);

  state.poll(0.0, &mut Tx::default());

  state.composed_mut().text = TextEdit::new("@");

  state.poll(0.0, &mut Tx::default());

  let (project, thread) = state.scope().unwrap();

  recording.requests([Request::Command(Command::Files { project, thread })]);
}

#[test]
fn alerts() {
  #[track_caller]
  fn case(mode: NotificationMode, focused: bool, posts: bool, sounds: bool) {
    let mut state = State::new();

    let (project, thread, run) = (
      ProjectId::generate(),
      ThreadId::generate(),
      RunId::generate(),
    );

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/foo/bar".into(),
      },
      Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: run,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread,
      },
    ] {
      state.model.apply(&event).unwrap();
    }

    state.receive(Message::Connected(Arc::new(Foo)), 0);

    state.preferences.notifications = mode;

    state.focus(focused);

    state.deliver(Event::RunFailed {
      id: run,
      message: "baz".into(),
      transcript: Transcript::default(),
    });

    let alert = Alert {
      body: "Failed: baz".into(),
      sound: Sound::Input,
      thread,
      title: "bar".into(),
    };

    assert_eq!(
      (state.alerts, state.chimes),
      (
        posts.then_some(alert).into_iter().collect(),
        sounds.then_some(Sound::Input).into_iter().collect(),
      ),
    );
  }

  case(NotificationMode::Off, false, false, false);
  case(NotificationMode::Notifications, false, true, false);
  case(NotificationMode::Notifications, true, false, false);
  case(NotificationMode::Sound, true, false, true);
  case(NotificationMode::NotificationsAndSound, false, true, true);

  let mut state = State::new();

  state.consent = Consent::Asked(NotificationMode::Notifications);

  let message = |permission| Message::Permission {
    mode: NotificationMode::Notifications,
    permission,
  };

  state.receive(message(rune_notify::Permission::Denied), 0);

  assert_eq!(
    (state.preferences.notifications, state.consent),
    (
      NotificationMode::Off,
      Consent::Refused(rune_notify::Permission::Denied),
    ),
  );

  state.notify_by(NotificationMode::Sound);

  assert_eq!(
    (state.preferences.notifications, state.consent),
    (NotificationMode::Sound, Consent::Unasked),
  );

  state.receive(message(rune_notify::Permission::Allowed), 0);

  assert_eq!(
    (state.preferences.notifications, state.consent),
    (NotificationMode::Sound, Consent::Unasked),
  );
}

#[test]
fn automation() {
  let mut state = State::new();

  scene::demo(&mut state);

  let recording = Recording::new(&mut state);

  let automation = AutomationId::generate();

  let spec = AutomationSpec {
    config: BTreeMap::new(),
    harness: "foo".parse().unwrap(),
    project: state.project().unwrap(),
    prompt: "bar".into(),
    schedule: Schedule::Interval {
      minutes: NonZeroU32::MIN,
    },
    title: "baz".into(),
  };

  state.run(Command::PauseAutomation {
    automation,
    paused: true,
  });

  let main = state.thread().unwrap();

  let linked = AutomationId::generate();

  for (id, thread) in [(automation, None), (linked, Some(main))] {
    state
      .model
      .apply(&Event::AutomationCreated {
        id,
        next: None,
        spec: spec.clone(),
        thread,
      })
      .unwrap();
  }

  state.select(Selection::Automations);

  state.submit(state.selection, false, &mut Tx::default());

  state.choose_model(
    state.selection,
    "foo".parse().unwrap(),
    "model".into(),
    "bar".into(),
  );

  state.choose_model(
    state.selection,
    "foo".parse().unwrap(),
    "mode".into(),
    "baz".into(),
  );

  state.composed_mut().text = TextEdit::new(" foo ");

  state.submit(state.selection, false, &mut Tx::default());

  assert_eq!(state.composed().text.text, "");

  assert_eq!(state.choices, Choices::default());

  state.automation_project(None);

  assert_eq!(state.project(), None);

  let scratch = ProjectId::generate();

  state
    .model
    .apply(&Event::ScratchCreated {
      id: scratch,
      root: "/foo".into(),
    })
    .unwrap();

  assert_eq!(state.project(), Some(scratch));

  state.automation_project(Some(spec.project));

  assert_eq!(state.project(), Some(spec.project));

  state.open_automation(linked);

  assert_eq!(state.selection, Selection::Thread(main));

  state.open_automation(automation);

  assert_eq!(state.selection, Selection::Thread(main));

  recording.requests([
    Request::Command(Command::PauseAutomation {
      automation,
      paused: true,
    }),
    Request::Create(NewThread {
      config: [
        ("mode".into(), "baz".into()),
        ("model".into(), "bar".into()),
      ]
      .into(),
      draft: DraftKey::Automation,
      harness: "foo".parse().unwrap(),
      placement: Placement::Worktree { base: None },
      project: spec.project,
      prompt: Prompt {
        attachments: Vec::new(),
        fresh: false,
        text: "foo\n\nSet this up as an automation with your \
                 create_automation tool: pick the schedule (cron in the \
                 server's local time, an interval or once), a short title, \
                 and a prompt that does the work on its own each run. Runs \
                 post in this thread, where I change the automation by \
                 talking to you. Pass harness: \"foo\" and options: \
                 {\"mode\": \"baz\", \"model\": \"bar\"} \
                 so each run uses the harness, model and permissions I \
                 picked. Then confirm the title and schedule back to me in \
                 a sentence or two. Don't do the work now unless I ask for \
                 a dry run."
          .into(),
      },
    }),
    Request::Command(Command::OpenScratch),
    Request::Visit {
      command: Command::OpenAutomation { automation },
      from: Selection::Thread(main),
    },
  ]);
}

#[test]
fn boot() {
  #[track_caller]
  fn case(message: Message, expected: Option<Boot>) {
    let mut state = State::new();

    state.connection = Connection::Booting(Boot::Connecting);

    state.receive(message, 0);

    let boot = match state.connection {
      Connection::Booting(boot) => Some(boot),
      _ => None,
    };

    assert_eq!(boot, expected);
  }

  case(Message::Starting, Some(Boot::Starting));
  case(
    Message::Notification(Notification::Event(Record {
      at: None,
      event: Event::ScratchCreated {
        id: ProjectId::generate(),
        root: "/foo".into(),
      },
      sequence: 1,
    })),
    Some(Boot::Connecting),
  );
  case(Message::Connected(Arc::new(Foo)), None);
  case(Message::Disconnected, None);
  case(Message::Failed("foo".into()), None);
  case(Message::Mismatch(Skew::Newer), None);
}

#[test]
fn branches() {
  let mut state = State::new();

  scene::demo(&mut state);

  state.preferences.details = Visibility::Hidden;

  let recording = Recording::new(&mut state);

  let project = state.project().unwrap();

  state.poll(0.0, &mut Tx::default());

  recording.requests([]);

  state.preferences.inspector = Visibility::Shown;

  state.poll(0.0, &mut Tx::default());

  recording.requests([Request::Command(Command::Branches {
    project,
    thread: None,
  })]);
}

#[test]
fn compare() {
  let mut state = State::new();

  scene::demo(&mut state);

  let recording = Recording::new(&mut state);

  let thread = state.thread().unwrap();

  let options = DiffOptions {
    base: Some("foo".into()),
    ignore_whitespace: false,
    scope: DiffScope::Changes,
  };

  state.compare(DiffOptions {
    scope: DiffScope::Uncommitted,
    ..options.clone()
  });

  assert_eq!(state.diff.options, options);

  recording.requests([Request::Command(Command::Diff { options, thread })]);
}

#[test]
fn copied() {
  let mut state = State::new();

  assert!(!state.copied("foo", 0));

  state.copied = Some(("foo".into(), 1_000));

  assert!(state.copied("foo", 1_999));

  assert!(!state.copied("foo", 2_000));

  assert!(!state.copied("bar", 1_000));
}

#[test]
fn attach() {
  let dir = tempfile::tempdir().unwrap();

  let data = Utf8Path::from_path(dir.path()).unwrap();

  let mut state = State::new();

  state.attachments = Some(Attachments::open(data).unwrap());

  let file = |name: &str, contents: &[u8]| {
    let path = data.join(name);

    std::fs::write(&path, contents).unwrap();

    path.as_str().parse::<Attachment>().unwrap()
  };

  let foo = file("foo", b"foo");

  let bar = file("bar", b"bar");

  let empty = file("baz", b"");

  let image = file(
    "qux.png",
    &encode_png_rgba8(2001, 1, &[0; 2001 * 4]).unwrap(),
  );

  let paths = |attachments: &[&Attachment]| {
    attachments
      .iter()
      .map(|attachment| attachment.path().into())
      .chain(["bar".into()])
      .collect::<Vec<PathBuf>>()
  };

  state.attached(Ok(Some(paths(&[&foo, &bar, &foo]))));

  state.attached(Ok(None));

  assert_eq!(state.composed().attachments, [foo.clone(), bar.clone()]);

  assert_eq!(state.error, None);

  state.detach(state.selection, &foo);

  assert_eq!(state.composed().attachments, [bar]);

  state.attached(Ok(Some(paths(&[&image, &empty, &image]))));

  assert_eq!(
    state.error.as_deref(),
    Some("'baz' is empty or could not be read."),
  );

  let [_, shrunk] = &state.composed().attachments[..] else {
    panic!("expected two attachments");
  };

  assert_eq!(
    (
      shrunk.name(),
      shrunk.path().starts_with(data.join("attachments")),
      probe_raster_with_format(
        &std::fs::read(shrunk.path()).unwrap(),
        ImageLimits::new(),
      )
      .unwrap()
      .0
      .encoded_size,
    ),
    ("qux.png", true, [2000, 1]),
  );

  state.attached(Err(FileDialogError("foo".into())));

  assert_eq!(state.error.as_deref(), Some("foo"));
}

#[test]
fn paste() {
  #[track_caller]
  fn case(
    scene: fn(&mut State),
    focused: bool,
    modifiers: Mods,
    content: &ClipboardContent,
    text: &str,
    attached: &[(&str, &[u8])],
  ) {
    let dir = tempfile::tempdir().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let clipboard = rune::clipboard::memory();

    clipboard.set_content(content.clone());

    let mut app = TestApp::scene(|s| {
      scene(s);
      s.attachments = Some(Attachments::open(data).unwrap());
    });

    app.runtime.use_clipboard(&clipboard);

    if focused {
      app.press("composer");
    }

    for _ in 0..2 {
      app.types(Key::Command('v'), modifiers).frame();
    }

    let draft = app.state().composed();

    assert_eq!(draft.text.text, text);

    assert_eq!(
      draft
        .attachments
        .iter()
        .map(|attachment| {
          (
            attachment.name().to_owned(),
            std::fs::read(attachment.path()).unwrap(),
          )
        })
        .collect::<Vec<(String, Vec<u8>)>>(),
      attached
        .iter()
        .map(|(name, contents)| ((*name).into(), contents.to_vec()))
        .collect::<Vec<(String, Vec<u8>)>>(),
    );
  }

  let command = Mods {
    cmd: true,
    ..Mods::default()
  };

  let inline = Mods {
    shift: true,
    ..command
  };

  let large = "a".repeat(PastedText::LARGE);

  let small = &large[1..];

  let image = ClipboardImage::from_rgba(1, 1, &[0; 4]).unwrap();

  let picture = ClipboardContent::new("").with_image(image.clone());

  let wide = ClipboardImage::from_rgba(2001, 1, &[0; 2001 * 4]).unwrap();

  let shrunk =
    Shrunk::new(Pasted::IMAGE, wide.png(), Attachment::IMAGE).unwrap();

  let wide = ClipboardContent::new("").with_image(wide);

  let copied = tempfile::NamedTempFile::new().unwrap();

  std::fs::write(copied.path(), "foo").unwrap();

  let name = copied.path().file_name().unwrap().to_str().unwrap();

  let files = ClipboardContent::new(name).with_files([copied.path().into()]);

  for focused in [false, true] {
    case(
      scene::demo,
      focused,
      command,
      &small.into(),
      &small.repeat(2),
      &[],
    );

    case(
      scene::demo,
      focused,
      command,
      &large.as_str().into(),
      "",
      &[("pasted-text.txt", large.as_bytes()); 2],
    );

    case(
      scene::demo,
      focused,
      inline,
      &large.as_str().into(),
      &large.repeat(2),
      &[],
    );

    case(
      scene::demo,
      focused,
      command,
      &picture,
      "",
      &[("pasted-image.png", image.png()); 2],
    );

    case(
      scene::demo,
      focused,
      command,
      &wide,
      "",
      &[("pasted-image.png", shrunk.contents.as_slice()); 2],
    );

    case(scene::demo, focused, command, &files, "", &[(name, b"foo")]);

    case(scene::question_input, focused, command, &picture, "", &[]);
  }
}

#[test]
fn paste_beside() {
  let dir = tempfile::tempdir().unwrap();

  let data = Utf8Path::from_path(dir.path()).unwrap();

  let clipboard = rune::clipboard::memory();

  let mut app = TestApp::scene(|s| {
    scene::side_chat(s);
    s.attachments = Some(Attachments::open(data).unwrap());
  });

  app.runtime.use_clipboard(&clipboard);

  let source = app.state().thread().unwrap();

  let side = app.state().side_chat().unwrap();

  let image = ClipboardImage::from_rgba(1, 1, &[0; 4]).unwrap();

  let command = Mods {
    cmd: true,
    ..Mods::default()
  };

  let inline = Mods {
    shift: true,
    ..command
  };

  app.press("side-composer");

  for (content, modifiers) in [
    (ClipboardContent::new("").with_image(image), command),
    ("a".repeat(PastedText::LARGE).as_str().into(), command),
    ("foo".into(), inline),
  ] {
    clipboard.set_content(content);

    app.types(Key::Command('v'), modifiers).frame();
  }

  let draft = |app: &TestApp, thread: ThreadId| {
    let draft = app.state().draft_in(Selection::Thread(thread));

    (draft.text.text.clone(), draft.attachments.clone())
  };

  let (text, attachments) = draft(&app, side);

  assert_eq!(
    (
      text,
      attachments
        .iter()
        .map(Attachment::name)
        .collect::<Vec<&str>>(),
    ),
    ("foo".into(), vec!["pasted-image.png", "pasted-text.txt"]),
  );

  app
    .press("attachment-1/remove")
    .press("close-side-chat")
    .update(|s, _| {
      s.sides.insert(source, side);
    })
    .shown("attachment-0")
    .press("side-send");

  let send = Command::Send {
    attachments: attachments[..1].to_vec(),
    harness: Some(HarnessName::default_harness()),
    mode: SendMode::Queue,
    text: "foo".parse().unwrap(),
    thread: side,
  };

  app
    .absent("attachment-0")
    .requests([Request::Command(send.clone())])
    .reply(send, Err("bar".into()))
    .error("Message not sent: bar");

  assert_eq!(draft(&app, side), ("foo".into(), attachments[..1].to_vec()));

  assert!(app.state().composed().is_empty());
}

#[test]
fn paste_editing() {
  let dir = tempfile::tempdir().unwrap();

  let data = Utf8Path::from_path(dir.path()).unwrap();

  let mut state = State::new();

  scene::question_input(&mut state);

  let run = RunId::generate();

  state
    .model
    .apply(&Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id: run,
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread: state.thread().unwrap(),
    })
    .unwrap();

  let recording = Recording::new(&mut state);

  state.attachments = Some(Attachments::open(data).unwrap());

  state.edit_queued(run);

  state.composed_mut().text = TextEdit::default();

  state.submit(state.selection, false, &mut Tx::default());

  let image = ClipboardImage::from_rgba(1, 1, &[0; 4]).unwrap();

  assert!(state.paste_file(
    state.selection,
    &ClipboardContent::new("").with_image(image)
  ));

  let attachments = state.composed().attachments.clone();

  state.submit(state.selection, false, &mut Tx::default());

  recording.requests([Request::Command(Command::EditRun {
    attachments,
    run,
    text: "".parse().unwrap(),
  })]);
}

#[test]
fn paste_unwritable() {
  let dir = tempfile::tempdir().unwrap();

  let data = Utf8Path::from_path(dir.path()).unwrap();

  let path = data.join("attachments");

  let mut state = State::new();

  state.attachments = Some(Attachments::open(data).unwrap());

  std::fs::remove_dir(&path).unwrap();

  std::fs::write(&path, "foo").unwrap();

  let image = ClipboardImage::from_rgba(1, 1, &[0; 4]).unwrap();

  assert!(state.paste_file(
    state.selection,
    &ClipboardContent::new("").with_image(image)
  ));

  assert_eq!(
    state.error,
    Some(format!("failed to write pasted file to `{path}`")),
  );

  assert_eq!(state.composed().attachments, []);
}

#[test]
fn native_file_dialogs() {
  FileDialogs::native();
}

#[test]
fn drafts() {
  let mut state = State::new();

  scene::demo(&mut state);

  let main = state.thread().unwrap();

  let other = state
    .numbered(0)
    .into_iter()
    .chain(state.numbered(1))
    .find(|thread| *thread != main)
    .unwrap();

  state.composed_mut().text = TextEdit::new("foo");

  let attachment = "/foo".parse::<Attachment>().unwrap();

  state.attach(state.selection, [attachment.clone()]);

  state.select(Selection::Thread(other));

  assert_eq!(state.composed().text.text, "");

  assert_eq!(state.composed().attachments, []);

  state.composed_mut().text = TextEdit::new("bar");

  state.select(Selection::Thread(main));

  assert_eq!(state.composed().text.text, "foo");

  assert_eq!(state.composed().attachments, [attachment]);

  state.composed_mut().attachments.clear();

  state.composed_mut().text = TextEdit::new(" ");

  state.select(Selection::Thread(other));

  assert_eq!(state.composed().text.text, "bar");

  state.select(Selection::Thread(main));

  assert_eq!(state.composed().text.text, "");

  let projects = state.projects();

  state.select(Selection::Project(projects[0]));

  state.composed_mut().text = TextEdit::new("baz");

  state.select(Selection::Project(projects[1]));

  assert_eq!(state.composed().text.text, "baz");
}

#[test]
fn triage() {
  let mut state = State::new();

  let project = ProjectId::generate();

  let threads = [ThreadId::generate(), ThreadId::generate()];

  state
    .model
    .apply(&Event::ProjectCreated {
      id: project,
      name: "foo".into(),
      root: "/foo".into(),
    })
    .unwrap();

  for id in threads {
    state
      .model
      .apply(&Event::ThreadCreated {
        id,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/foo/bar".into(),
      })
      .unwrap();
  }

  let recording = Recording::new(&mut state);

  let [first, second] = threads;

  state.select(Selection::Thread(first));

  state.clock.now = || 0;

  state.triage(Bulk::Archive, &[first]);

  assert_eq!(state.selection, Selection::Thread(second));

  assert!(state.undo(Undo::DURATION - 1));

  assert!(!state.undo(0));

  state.bulk(Bulk::Snooze, &[first], Some(Timestamp::from(1)));

  assert!(!state.undo(Undo::DURATION));

  state.receive(
    Message::Reply {
      command: Command::SnoozeThread {
        thread: first,
        until: Some(Timestamp::from(1)),
      },
      result: Err("foo".into()),
    },
    0,
  );

  assert_eq!(state.undo, None);

  recording.requests([
    Request::Command(Command::ArchiveThread {
      archived: true,
      thread: first,
    }),
    Request::Command(Command::ArchiveThread {
      archived: false,
      thread: first,
    }),
    Request::Command(Command::SnoozeThread {
      thread: first,
      until: Some(Timestamp::from(1)),
    }),
  ]);

  let mut drawer = Drawer::default();

  drawer.add(Terminal::canned(1, ""));

  state.drawers.insert(second, drawer);

  for dialog in [
    Dialog::Confirm(Confirm::CloseTerminal {
      id: 1,
      thread: first,
    }),
    Dialog::Rewind(RunId::generate()),
  ] {
    state.overlays.dialog = Some(dialog);

    state.select(Selection::Thread(second));

    assert!(state.overlays.dialog.is_none());
  }

  state.composed_mut().text = TextEdit::new("foo");

  state.overlays.dialog =
    Some(Dialog::Confirm(Confirm::DeleteThreads(vec![second])));

  state.drawers.insert(second, Drawer::default());

  state.commit_messages.insert(second, TextEdit::new("foo"));

  state.tails.insert(second, Vec::new());

  state.deliver(Event::ThreadDeleted { id: second });

  assert!(state.overlays.dialog.is_none());

  assert_eq!(state.selection, Selection::Thread(first));

  assert!(!state.drafts.contains_key(&DraftKey::Thread(second)));

  assert!(state.drawers.is_empty());

  assert!(state.commit_messages.is_empty());

  assert!(state.tails.is_empty());

  state.deliver(Event::ThreadDeleted { id: first });

  assert_eq!(state.selection, Selection::Project(project));

  state.branches.insert(project, Listing::Loading);

  state.deliver(Event::ProjectRemoved { id: project });

  assert!(state.branches.is_empty());
}

#[test]
fn bulk() {
  let mut state = State::new();

  let project = ProjectId::generate();

  state
    .model
    .apply(&Event::ProjectCreated {
      id: project,
      name: "foo".into(),
      root: "/foo".into(),
    })
    .unwrap();

  for _ in 0..3 {
    state
      .model
      .apply(&Event::ThreadCreated {
        id: ThreadId::generate(),
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/foo/bar".into(),
      })
      .unwrap();
  }

  let recording = Recording::new(&mut state);

  let [first, second, third] = state.row_threads()[..] else {
    panic!("expected three rows");
  };

  let archive = |thread: ThreadId| Command::ArchiveThread {
    archived: true,
    thread,
  };

  let refuse = |state: &mut State, thread: ThreadId| {
    state.receive(
      Message::Reply {
        command: archive(thread),
        result: Err("foo".into()),
      },
      0,
    );

    state.error.take()
  };

  let notice =
    |state: &State| state.undo.as_ref().map(|(undo, _)| undo.notice());

  state.select(Selection::Thread(third));

  state.pick_one(second);

  assert_eq!(state.picked(), [second, third]);

  state.triage(Bulk::Pin, &[first]);

  assert_eq!(state.picked(), [second, third]);

  state.bulk(Bulk::Archive, &[first, second, third], None);

  assert_eq!(state.selection, Selection::Project(project));

  assert_eq!(state.picked(), []);

  assert_eq!(notice(&state).as_deref(), Some("Archived 3,"));

  assert_eq!(
    refuse(&mut state, second).as_deref(),
    Some("Could not archive 1 of 3 threads: foo"),
  );

  assert_eq!(notice(&state).as_deref(), Some("Archived 2,"));

  state.receive(
    Message::Reply {
      command: archive(first),
      result: Ok(Response::Done),
    },
    0,
  );

  assert_eq!(
    refuse(&mut state, third).as_deref(),
    Some("Could not archive 2 of 3 threads: foo"),
  );

  assert_eq!(refuse(&mut state, third).as_deref(), Some("foo"));

  assert_eq!(notice(&state).as_deref(), Some("Archived,"));

  state.select(Selection::Thread(second));

  state.bulk(Bulk::Settle, &[second, third], None);

  assert_eq!(state.selection, Selection::Thread(first));

  state.pick_through(third);

  assert_eq!(state.picked(), [first, second, third]);

  state.deliver(Event::ThreadDeleted { id: second });

  assert_eq!(state.picked(), [first, third]);

  let snooze = |thread: ThreadId| Command::SnoozeThread {
    thread,
    until: Some(Timestamp::from(3_600_000)),
  };

  state.clock = WallClock {
    now: || 0,
    offset: |_| 0,
  };

  state.snooze_custom(state.picked(), &mut Tx::default());

  state.submit_dialog();

  state.reply(snooze(first), Err("foo".into()));

  state.submit_dialog();

  state.reply(snooze(third), Ok(Response::Done));

  let Some(Dialog::Snooze(form)) = &state.overlays.dialog else {
    panic!("the dialog closed");
  };

  assert_eq!(
    form.phase.refusal(),
    Some("Could not snooze 1 of 2 threads: foo"),
  );

  recording.requests(
    [Command::PinThread {
      pinned: true,
      thread: first,
    }]
    .into_iter()
    .chain([first, second, third].map(archive))
    .chain([second, third].map(|thread| Command::CloseThread { thread }))
    .chain([first, third].map(snooze))
    .map(Request::Command),
  );
}

#[test]
fn visited() {
  #[track_caller]
  fn case(meanwhile: impl FnOnce(&mut State, ThreadId), stays: bool) {
    let mut state = State::new();

    scene::demo(&mut state);

    let thread = state.thread().unwrap();

    meanwhile(&mut state, thread);

    let fork = ThreadId::generate();

    let expected = if stays {
      state.selection
    } else {
      Selection::Thread(fork)
    };

    state.receive(
      Message::Visited {
        command: Command::ForkThread {
          maker: None,
          run: None,
          thread,
        },
        from: Selection::Thread(thread),
        result: Ok(Response::ThreadCreated { thread: fork }),
      },
      0,
    );

    assert_eq!(state.selection, expected);
  }

  case(|_, _| {}, false);

  case(|state, _| state.select(Selection::Inbox), true);

  case(
    |state, thread| {
      let branch = state.model.threads()[&thread].branch.clone();

      let mut dialog = CommitDialog::new(branch, thread);

      dialog.message.insert("foo");

      state.overlays.dialog = Some(Dialog::Commit(dialog));
    },
    true,
  );
}

#[test]
fn unsent() {
  let mut state = State::new();

  scene::demo(&mut state);

  let main = state.thread().unwrap();

  let attachment = "/foo".parse::<Attachment>().unwrap();

  let unsent = |text: &str, thread: Option<ThreadId>| match thread {
    Some(thread) => Message::Reply {
      command: Command::Send {
        attachments: vec![attachment.clone()],
        harness: None,
        mode: SendMode::Fresh,
        text: text.parse().unwrap(),
        thread,
      },
      result: Err("bar".into()),
    },
    None => Message::Unsent {
      draft: DraftKey::Hero,
      error: "bar".into(),
      prompt: Prompt {
        attachments: vec![attachment.clone()],
        fresh: false,
        text: text.into(),
      },
    },
  };

  state.receive(unsent("foo", Some(main)), 0);

  assert_eq!(state.error.as_deref(), Some("Message not sent: bar"));

  assert_eq!(state.composed().text.text, "foo");

  assert_eq!(state.composed().attachments, vec![attachment.clone()]);

  assert!(state.fresh(state.selection));

  state.composed_mut().attachments.clear();

  state.composed_mut().text = TextEdit::new("baz");

  state.receive(unsent("foo", Some(main)), 0);

  assert_eq!(state.composed().text.text, "foo\n\nbaz");

  assert_eq!(state.composed().attachments, vec![attachment.clone()]);

  state.receive(unsent("foo", None), 0);

  state.receive(unsent("qux", None), 0);

  state.select(Selection::None);

  assert_eq!(state.composed().text.text, "qux\n\nfoo");

  assert_eq!(
    state.composed().attachments,
    [attachment.clone(), attachment.clone()]
  );

  let recording = Recording::new(&mut state);

  let project = state.hero().unwrap();

  let placement = Placement::Worktree {
    base: Some("foo".into()),
  };

  state.placement.set(project, placement.clone());

  state.submit(state.selection, false, &mut Tx::default());

  recording.requests([Request::Create(NewThread {
    config: BTreeMap::new(),
    draft: DraftKey::Hero,
    harness: "claude-code".parse().unwrap(),
    placement: placement.clone(),
    project,
    prompt: Prompt {
      attachments: vec![attachment.clone(), attachment],
      fresh: false,
      text: "qux\n\nfoo".into(),
    },
  })]);

  assert_eq!(state.placement(project), placement);

  let created = || Message::Created {
    draft: DraftKey::Hero,
    thread: main,
  };

  state.select(Selection::Automations);

  state.receive(created(), 0);

  assert_eq!(state.selection, Selection::Automations);

  state.composed_mut().text = TextEdit::new("baz");

  state.receive(
    Message::Unsent {
      draft: DraftKey::Automation.created(main),
      error: "bar".into(),
      prompt: Prompt {
        attachments: Vec::new(),
        fresh: false,
        text: AutomationDraft::setup(
          "foo",
          &"bar".parse().unwrap(),
          &BTreeMap::new(),
        ),
      },
    },
    0,
  );

  assert_eq!(state.composed().text.text, "foo\n\nbaz");

  assert_eq!(DraftKey::Hero.created(main), DraftKey::Thread(main));

  state.select(Selection::None);

  state.receive(created(), 0);

  assert_eq!(state.selection, Selection::Thread(main));
}

#[test]
fn edit() {
  let mut state = State::new();

  scene::demo(&mut state);

  let thread = state.thread().unwrap();

  let runs = state
    .model
    .runs_of(thread)
    .map(|(id, run)| (id, run.prompt.clone(), run.state.clone()))
    .collect::<Vec<(RunId, String, RunState)>>();

  let (run, prompt, _) = runs[0].clone();

  let recording = Recording::new(&mut state);

  state.composed_mut().text = TextEdit::new("foo");

  state.edit(run);

  assert!(state.overlays.dialog.is_none());

  assert_eq!(state.error.take().as_deref(), Some(REWIND_BUSY));

  for (id, _, run) in &runs {
    if matches!(run, RunState::Queued | RunState::Running) {
      state
        .model
        .apply(&Event::RunFailed {
          id: *id,
          message: "bar".into(),
          transcript: Transcript::default(),
        })
        .unwrap();
    }
  }

  state.edit(run);

  assert_matches!(state.overlays.dialog, Some(Dialog::Rewind(id)) if id == run);

  state.rewind(run, true, &mut Tx::default());

  assert!(state.overlays.dialog.is_none());

  let command = Command::Rewind { files: true, run };

  recording.requests([Request::Command(command.clone())]);

  state.receive(
    Message::Reply {
      command: command.clone(),
      result: Err("baz".into()),
    },
    0,
  );

  assert_eq!(state.error.take().as_deref(), Some("baz"));

  assert_eq!(state.composed().text.text, "foo");

  state.rewind(run, true, &mut Tx::default());

  recording.requests([Request::Command(command)]);

  state.deliver(Event::ThreadRewound { run, thread });

  assert_eq!(state.composed().text.text, format!("{prompt}\n\nfoo"));

  recording.requests([Request::Command(Command::ViewThread {
    run: state.model.unread(thread).unwrap(),
    thread,
  })]);

  let attached = RunId::generate();

  for event in [
    Event::RunQueued {
      attachments: vec!["/foo".parse().unwrap()],
      fresh: false,
      id: attached,
      origin: Origin::User,
      prompt: "bar".into(),
      steer: false,
      thread,
    },
    Event::RunFailed {
      id: attached,
      message: "bar".into(),
      transcript: Transcript::default(),
    },
  ] {
    state.model.apply(&event).unwrap();
  }

  state.rewind(attached, false, &mut Tx::default());

  recording.requests([Request::Command(Command::Rewind {
    files: false,
    run: attached,
  })]);

  state.deliver(Event::ThreadRewound {
    run: attached,
    thread,
  });

  recording.requests([Request::Command(Command::ViewThread {
    run: attached,
    thread,
  })]);

  assert_eq!(state.composed().attachments, ["/foo".parse().unwrap()]);
}

#[test]
fn edit_settled() {
  let mut state = State::new();

  let (thread, runs) = turned(&mut state, &[&["foo"]]);

  let session = state.model.runs()[&runs[0]].session.unwrap();

  state.deliver(Event::SessionEnded { id: session });

  state.deliver(Event::ThreadClosed { id: thread });

  state.edit(runs[0]);

  assert_matches!(state.overlays.dialog, None);

  assert_eq!(state.error.as_deref(), Some("Un-settle the thread first."));
}

#[test]
fn rewind_dialog_closes_with_its_turn() {
  let mut state = State::new();

  let (thread, runs) = turned(&mut state, &[&["foo"], &["bar"]]);

  state.edit(runs[1]);

  assert_matches!(state.overlays.dialog, Some(Dialog::Rewind(run)) if run == runs[1]);

  state.deliver(Event::ThreadRewound {
    run: runs[0],
    thread,
  });

  assert_matches!(state.overlays.dialog, None);
}

#[test]
fn sample() {
  let mut state = State::new();

  scene::demo(&mut state);

  assert_eq!(state.sample(0), None);

  let recording = Recording::new(&mut state);

  assert_eq!(state.sample(0), Some(Duration::from_millis(2000)));
  assert_eq!(state.sample(500), Some(Duration::from_millis(1500)));
  assert_eq!(state.sample(2000), Some(Duration::from_millis(2000)));

  state.preferences.details = Visibility::Hidden;

  assert_eq!(state.sample(4000), None);

  recording.requests([
    Request::Command(Command::Machine),
    Request::Command(Command::Machine),
  ]);

  state.receive(Message::Mismatch(Skew::Newer), 0);

  assert_eq!(state.machine, None);
}

#[test]
fn scenes_stay_offline() {
  for (name, scene) in scene::SCENES.iter() {
    let mut state = State::new();

    scene(&mut state);

    assert_eq!(state.mode, Mode::Scene, "{name}");

    state
      .model
      .check()
      .unwrap_or_else(|err| panic!("{name}: {err}"));
  }
}

#[test]
fn listed() {
  let mut state = State::new();

  state.harnesses = ["foo", "bar", "baz", "qux", "quux"]
    .map(|name| HarnessInfo {
      label: name.to_uppercase(),
      ..HarnessInfo::local(name.parse().unwrap())
    })
    .into();

  for (harness, status, options) in [
    ("foo", ProbeStatus::Disabled, Vec::new()),
    ("bar", ProbeStatus::Unauthenticated, Vec::new()),
    ("baz", ProbeStatus::Missing, Vec::new()),
    ("qux", ProbeStatus::Checking, Vec::new()),
    (
      "quux",
      ProbeStatus::Checking,
      vec![ConfigOption {
        category: None,
        current: "foo".into(),
        id: "bar".into(),
        name: "baz".into(),
        values: Vec::new(),
      }],
    ),
  ] {
    state
      .model
      .apply(&Event::HarnessProbed {
        harness: harness.parse().unwrap(),
        probe: Probe {
          account: None,
          auth: Vec::new(),
          message: None,
          options,
          status,
          support: None,
          version: None,
        },
      })
      .unwrap();
  }

  assert_eq!(
    state.listed(state.selection),
    ["quux", "bar", "qux"]
      .map(|name| name.parse::<HarnessName>().unwrap())
      .iter()
      .collect::<Vec<&HarnessName>>(),
  );

  state.choices.choose("baz".parse().unwrap());

  assert_eq!(
    state.listed(state.selection),
    ["quux", "bar", "baz", "qux"]
      .map(|name| name.parse::<HarnessName>().unwrap())
      .iter()
      .collect::<Vec<&HarnessName>>(),
  );

  assert_eq!(state.label(&"bar".parse().unwrap()), "BAR");

  assert_eq!(state.label(&"corge".parse().unwrap()), "corge");
}

#[test]
fn providers() {
  let mut state = State::new();

  let recording = Recording::new(&mut state);

  let change =
    |key: &str, value: Option<SettingValue>| mikage_protocol::Change {
      key: key.parse().unwrap(),
      scope: mikage_protocol::Scope::Global,
      value,
    };

  state.builtins = vec![HarnessInfo {
    builtin: true,
    enabled: false,
    label: "Foo".into(),
    program: "foo".into(),
    ..HarnessInfo::local("foo".parse().unwrap())
  }];

  state.list_harnesses();

  state.add_provider(&mut Tx::default());

  state.add_next();

  let adding = state.overlays.form_mut::<AddProvider>().unwrap();

  assert_eq!(
    (adding.id.text.as_str(), adding.instance.label.text.as_str()),
    ("foo-2", "Foo 2"),
  );

  adding.id = TextEdit::new("foo");

  state.add_next();

  let adding = state.overlays.form_mut::<AddProvider>().unwrap();

  assert_eq!(
    (&adding.step, adding.instance.phase.refusal()),
    (&AddStep::Identity, Some("`foo` already exists.")),
  );

  adding.id = TextEdit::new("bar");

  state.add_next();

  let live = mem::replace(&mut state.connection, Connection::Unreachable);

  state.add_next();

  assert_eq!(
    state.overlays.form_mut::<AddProvider>().unwrap().id.text,
    "bar"
  );

  state.connection = live;

  state.add_next();

  let added = vec![
    change("harness.bar.base", Some("foo".into())),
    change("harness.bar.label", Some("Foo 2".into())),
    change("harness.bar.enabled", Some(SettingValue::Bool(true))),
  ];

  let add = Command::ConfigureSettings {
    changes: added.clone(),
  };

  state.reply(add.clone(), Err("baz".into()));

  let adding = state.overlays.form_mut::<AddProvider>().unwrap();

  assert_eq!(
    (adding.id.text.as_str(), adding.instance.phase.refusal()),
    ("bar", Some("baz")),
  );

  state.add_next();

  state.reply(add.clone(), Ok(Response::Done));

  assert!(state.overlays.dialog.is_none());

  let bar = "bar".parse::<HarnessName>().unwrap();

  assert_eq!(state.provider, Some(bar.clone()));

  for change in added
    .into_iter()
    .chain([change("harness.bar.option.model", Some("baz".into()))])
  {
    state.model.apply(&change.into()).unwrap();
  }

  state.list_harnesses();

  *state.edit_instance(&bar).variable(0) = Variable {
    hidden: SecretInput::new("quux"),
    ..Variable::stored("QUX")
  };

  state.save_instance();

  let save = Command::ConfigureSettings {
    changes: vec![change("harness.bar.secret.QUX", Some("quux".into()))],
  };

  state.reply(save.clone(), Err("foo".into()));

  let instance = state.edit_instance(&bar);

  assert_eq!(
    (
      instance.phase.refusal(),
      instance.variables[0].hidden.expose_secret(str::to_owned),
    ),
    (Some("foo"), "quux".into()),
  );

  state.save_instance();

  state.reply(save.clone(), Ok(Response::Done));

  let instance = state.edit_instance(&bar);

  assert_eq!(
    (
      &instance.phase,
      instance.variables[0].hidden.expose_secret(str::to_owned),
    ),
    (&FormPhase::Editing, String::new()),
  );

  recording
    .requests([add.clone(), add, save.clone(), save].map(Request::Command));

  state.toggle_enabled(&"foo".parse().unwrap());

  state.toggle_enabled(&"bar".parse().unwrap());

  state.confirm(
    Confirm::Provider {
      action: ProviderAction::Reset,
      harness: "bar".parse().unwrap(),
    },
    &mut Tx::default(),
  );

  state.confirm(
    Confirm::Provider {
      action: ProviderAction::Remove,
      harness: "bar".parse().unwrap(),
    },
    &mut Tx::default(),
  );

  recording.requests([
    Request::Command(Command::ConfigureSettings {
      changes: vec![change(
        "harness.foo.enabled",
        Some(SettingValue::Bool(true)),
      )],
    }),
    Request::Command(Command::ConfigureSettings {
      changes: vec![change("harness.bar.enabled", None)],
    }),
    Request::Command(Command::ConfigureSettings {
      changes: vec![
        change("harness.bar.base", None),
        change("harness.bar.enabled", None),
        change("harness.bar.label", None),
      ],
    }),
    Request::Command(Command::ConfigureSettings {
      changes: vec![
        change("harness.bar.base", None),
        change("harness.bar.enabled", None),
        change("harness.bar.label", None),
        change("harness.bar.option.model", None),
      ],
    }),
  ]);
}

#[test]
fn locate() {
  #[track_caller]
  fn case(state: &State, url: &str, expected: Option<(&str, &str)>) {
    assert_eq!(
      state.locate(url).map(|target| (
        target.path.to_string(),
        state.relative(state.thread(), &target.path).to_string()
      )),
      expected.map(|(full, relative)| (full.into(), relative.into())),
    );
  }

  let mut state = State::new();

  scene::demo(&mut state);

  let worktree = state.model.threads()[&state.thread().unwrap()]
    .worktree
    .clone();

  let bar = worktree.join("bar.rs");

  case(&state, "/foo/bar.rs", Some(("/foo/bar.rs", "/foo/bar.rs")));
  case(
    &state,
    "file:///foo/bar.rs#L1",
    Some(("/foo/bar.rs", "/foo/bar.rs")),
  );
  case(
    &state,
    "/foo/bar.rs:1:2",
    Some(("/foo/bar.rs", "/foo/bar.rs")),
  );
  case(&state, "bar.rs", Some((bar.as_str(), "bar.rs")));
  case(&state, "bar.rs:12", Some((bar.as_str(), "bar.rs")));
  case(&state, "https://foo.com/bar", None);
  case(&state, "mailto:foo", None);
  case(&state, "#bar", None);

  assert_eq!(
    state.locate("bar.rs:12:3"),
    Some(
      Target::new(bar)
        .position(Position::new(12, Some(3)))
        .root(Some(worktree)),
    ),
  );

  assert_eq!(
    state.locate("/foo/bar.rs#L12"),
    Some(Target::new("/foo/bar.rs").position(Position::new(12, None))),
  );
}

#[test]
fn markdown() {
  let mut state = State::new();

  scene::demo(&mut state);

  assert_eq!(
    state.markdown(state.thread().unwrap()),
    indoc! {"
      # Port sidebar to SplitView

      ## You

      Port the sidebar to SplitView and draw thread status with our own glyphs.

      ## Agent

      `RowStatus::Other` already takes a custom glyph, so the rows can keep their layout.

      Done. [sidebar.rs](crates/mikage-ui/src/sidebar.rs) is a `SplitView` now, and rows draw their status through `RowStatus::Other`, so the glyphs match the rest of the app.

      ```rust
      SplitView::new(main)
        .sidebar(&s.sidebar, |s| &mut s.sidebar, sidebar(s, &k))
        .build(&k)
      ```

      The pane springs open on `GLIDE` and keeps its width between launches.

      ## You

      Now make rows re-sort when a thread starts waiting, with a spring.
    "},
  );
}

#[test]
fn receive() {
  let mut state = State::new();

  state.connection = Connection::Booting(Boot::Connecting);

  state.stop(RunId::generate(), 0);

  assert_eq!(state.error, None);

  state.receive(Message::Connected(Arc::new(Foo)), 0);

  assert_eq!(state.error, None);

  let session = SessionId::generate();

  let thread = ThreadId::generate();

  let run = RunId::generate();

  state.receive(
    Message::Notification(Notification::Update(Update {
      event: AgentEvent::MessageChunk { text: "foo".into() },
      run,
      session,
    })),
    0,
  );

  assert_eq!(
    state.streams[&run].items(),
    [Item::Message { text: "foo".into() }],
  );

  state.receive(
    Message::Notification(Notification::Tail(Tail {
      run,
      session,
      transcript: Transcript::from(vec![Item::Message { text: "bar".into() }]),
    })),
    0,
  );

  assert_eq!(
    state.streams[&run].items(),
    [Item::Message { text: "bar".into() }],
  );

  state.deliver(Event::RunStarted {
    id: RunId::generate(),
    prompt: "foo".into(),
    session,
  });

  assert_eq!(
    state.error.take(),
    Some(format!("session `{session}` not found")),
  );

  state.receive(Message::Select(Selection::Thread(thread)), 0);

  assert_eq!(state.selection, Selection::Thread(thread));

  state.receive(Message::Disconnected, 0);

  assert_eq!(
    state.notice(),
    Some("Lost connection to the mikage server."),
  );

  assert!(state.offline());

  state.receive(Message::Connected(Arc::new(Foo)), 0);

  assert_eq!(state.error, None);

  assert!(!state.offline());

  state.receive(Message::Mismatch(Skew::Newer), 0);

  assert_eq!(
    state.notice(),
    Some(
      "The mikage server is a newer build than this app. Update the app to \
       connect."
    ),
  );

  state.receive(Message::Mismatch(Skew::Older), 0);

  assert_eq!(
    state.notice(),
    Some(
      "The mikage server is an older build than this app. Restart it to \
       connect."
    ),
  );

  assert!(state.offline());

  state.receive(Message::Connected(Arc::new(Foo)), 0);

  assert_eq!(state.error, None);
}

#[test]
fn error_outlives_an_outage() {
  let mut state = State::new();

  state.receive(Message::Connected(Arc::new(Foo)), 0);

  state.receive(Message::Error("foo".into()), 0);

  state.receive(Message::Disconnected, 0);

  assert_eq!(
    state.notice(),
    Some("Lost connection to the mikage server."),
  );

  state.dismiss();

  assert_eq!(state.notice(), Some("foo"));

  state.receive(Message::Connected(Arc::new(Foo)), 0);

  assert_eq!(state.notice(), Some("foo"));
}

#[test]
fn unread() {
  let mut state = State::new();

  let (thread, runs) = turned(&mut state, &[&[]]);

  let recording = Recording::default();

  state.preferences.inspector = Visibility::Shown;

  let options = state.diff.options.clone();

  state.receive(Message::Connected(recording.remote()), 0);

  recording.requests([
    Request::Command(Command::ViewThread {
      run: runs[0],
      thread,
    }),
    Request::Command(Command::Diff { options, thread }),
  ]);

  state.preferences.inspector = Visibility::Hidden;

  state.receive(Message::Disconnected, 0);

  state.receive(Message::Connected(recording.remote()), 0);

  recording.requests([Request::Command(Command::ViewThread {
    run: runs[0],
    thread,
  })]);
}

#[test]
fn persist() {
  #[track_caller]
  fn kept(mut state: State, path: &Utf8Path) {
    let json = std::fs::read_to_string(path).unwrap();

    state.preferences.wrap = false;

    state.persist();

    assert_eq!(std::fs::read_to_string(path).unwrap(), json);
  }

  fn state() -> State {
    let mut state = State::new();

    state.editors = vec![Editor::Zed, Editor::Cursor];

    state
  }

  let dir = TempDir::new().unwrap();

  let path = Utf8Path::from_path(dir.path()).unwrap().join("foo.json");

  let mut saved = state();

  saved.restore(path.clone());

  saved.persist();

  assert!(!path.exists());

  saved.preferences.appearance = Appearance::Light;

  saved.choose_theme("dusk", None);

  saved.choose_theme("paper", None);

  saved.preferences.editor = Some("Cursor".into());

  saved.preferences.send_key = SendKey::CommandEnter;

  saved.preferences.follow_up = FollowUp::Queue;

  saved.preferences.grouping = Grouping::Flat;

  saved.notify_by(NotificationMode::Sound);

  let project = ProjectId::generate();

  saved.fold(project);

  saved.preferences.sidebar = Visibility::Hidden;

  saved.preferences.split = true;

  saved.preferences.text_size = TextSize::Large;

  let thread = ThreadId::generate();

  saved.preferences.pick(thread, Scope::Latest);

  saved.preferences.inspector_width = 400.0;

  saved.resizing = Some(Divider::Inspector);

  saved.persist();

  assert!(!path.exists());

  saved.resizing = None;

  saved.preferences.sidebar_width = 300.0;

  saved.persist();

  let mut restored = state();

  restored.restore(path.clone());

  assert_eq!(
    restored.preferences,
    Preferences {
      appearance: Appearance::Light,
      collapsed_projects: [project].into(),
      dark_theme: "dusk".into(),
      details: Visibility::Shown,
      editor: Some("Cursor".into()),
      file_tree: Visibility::Hidden,
      follow_up: FollowUp::Queue,
      grouping: Grouping::Flat,
      ignore_whitespace: true,
      inspector: Visibility::Hidden,
      inspector_width: 400.0,
      latest_release: None,
      light_theme: "paper".into(),
      notifications: NotificationMode::Sound,
      project_scope: None,
      scope: Scope::Latest,
      scopes: [(thread, Scope::Latest)].into(),
      send_key: SendKey::CommandEnter,
      sidebar: Visibility::Hidden,
      sidebar_width: 300.0,
      split: true,
      test_files: Visibility::Shown,
      text_size: TextSize::Large,
      update_check: UpdateCheck::Daily,
      update_due: None,
      wrap: true,
    },
  );

  assert_eq!(restored.diff.state.mode(), DiffMode::Split);

  assert_eq!(restored.editor(), Some(Editor::Cursor));

  restored.editors.pop();

  assert_eq!(restored.editor(), Some(Editor::Zed));

  assert_eq!(restored.preferences.editor, Some("Cursor".into()));

  let mut demo = state();

  demo.mode = Mode::Demo;

  demo.restore(path.clone());

  assert_eq!(demo.preferences, restored.preferences);

  let theme = path.with_file_name("bar.json");

  std::fs::write(
    &theme,
    r##"{
      "name": "Bar",
      "appearance": "dark",
      "canvas": "#101010",
      "accent": "#80c0ff"
    }"##,
  )
  .unwrap();

  demo.browsed_theme(Ok(Some(theme.into())));

  assert_eq!(demo.error, None);

  assert!(demo.gallery.skin("bar.json").is_some());

  assert!(!path.with_file_name("themes").exists());

  kept(demo, &path);

  std::fs::write(&path, "foo").unwrap();

  let mut broken = state();

  broken.restore(path.clone());

  assert_eq!(
    broken.error,
    Some(format!(
      "failed to parse settings `{path}`; settings will not be saved"
    )),
  );

  kept(broken, &path);
}

#[test]
fn updates() {
  fn version(text: &str) -> Version {
    text.parse().unwrap()
  }

  fn check(state: &mut State, latest: Option<&str>, now: i64) {
    state.releases = Some(Arc::new(Canned(latest.map(version))));

    state.check(now);

    assert_eq!(state.updates, Updates::Checking);

    assert!(!state.due(now + State::DAY));

    let message = state.receiver.try_recv().unwrap();

    state.receive(message, now);
  }

  let mut state = State::new();

  state.version = version("1.2.3");

  state.check(0);

  assert_eq!(state.updates, Updates::Idle);

  assert!(!state.due(0));

  check(&mut state, Some("1.3.0"), 1);

  assert_eq!(
    (&state.updates, state.update()),
    (&Updates::Checked, Some(version("1.3.0"))),
  );

  assert!(!state.due(State::DAY));

  assert!(state.due(State::DAY + 1));

  assert!(state.due(0));

  state.preferences.update_check = UpdateCheck::Manual;

  assert!(!state.due(State::DAY + 1));

  state.version = version("1.3.0");

  assert_eq!(state.update(), None);

  check(&mut state, None, 2);

  assert_eq!(
    (&state.updates, state.preferences.latest_release),
    (&Updates::Failed, Some(version("1.3.0"))),
  );

  let restarted = State {
    preferences: Preferences {
      update_check: UpdateCheck::Daily,
      ..state.preferences.clone()
    },
    releases: state.releases.clone(),
    ..State::new()
  };

  assert!(!restarted.due(State::HOUR + 1));

  assert!(restarted.due(State::HOUR + 2));
}

#[test]
fn upgrading() {
  const SEED: [u8; 32] = [1; 32];

  type Rig = (TestApp, Arc<AtomicBool>, io::PipeWriter, mpsc::Receiver<()>);

  fn version(text: &str) -> Version {
    text.parse().unwrap()
  }

  fn rig(
    blocked: Option<&'static str>,
    manifest: Manifest,
    scene: fn(&mut State),
    seen: Option<u64>,
  ) -> Rig {
    let (reader, writer) = io::pipe().unwrap();

    let (sender, wakes) = mpsc::channel();

    let installed = Arc::new(AtomicBool::new(false));

    let config = Upgrade::config(
      &[PublicKey(public_key_from_secret(&SEED))],
      version("1.2.3"),
    );

    let store = Arc::new(MemoryUpdateStore::new(StoreData {
      last_sequence: seen.map(|last_sequence| SequenceState {
        last_digest: String::new(),
        last_sequence,
      }),
      ..StoreData::default()
    }));

    let engine = Upgrade::engine(
      &config,
      Manifest::FEED,
      store.clone(),
      Arc::new(Served {
        manifest,
        payload: Mutex::new(Some(reader)),
      }),
    );

    let platform = {
      let engine = engine.clone();
      let installed = installed.clone();

      move || {
        Some(Arc::new(Staging {
          directory: TempDir::new().unwrap(),
          engine,
          found: Mutex::default(),
          installed,
        }) as Arc<dyn Platform>)
      }
    };

    let upgrade = Upgrade::new(
      Box::new(move || blocked.map(Into::into)),
      &config,
      engine,
      Box::new(platform),
      store,
      Arc::new(move || {
        sender.send(()).ok();
      }),
    );

    let app = TestApp::scene(|s| {
      scene(s);
      s.overlays.open(Modal::Settings(Pane::About));
      s.preferences.latest_release = Some(version("1.3.0"));
      s.updater = Some(Box::new(upgrade));
      s.version = version("1.2.3");
    });

    (app, installed, writer, wakes)
  }

  #[track_caller]
  fn case(install: Install, mode: Mode, expected: bool) {
    let state = State {
      install,
      mode,
      ..State::new()
    };

    let (mut app, ..) =
      rig(None, Manifest::signed(None, 1, "1.3.0"), |_| {}, None);

    let updater = state.upgrade(|| app.runtime.state.updater.take());

    assert_eq!(updater.is_some(), expected);
  }

  #[track_caller]
  fn until(
    app: &mut TestApp,
    wakes: &mpsc::Receiver<()>,
    done: impl Fn(&TestApp) -> bool,
  ) {
    while !done(app) {
      wakes.recv().unwrap();
      app.poll();
    }
  }

  #[track_caller]
  fn refused(
    blocked: Option<&'static str>,
    manifest: Manifest,
    seen: Option<u64>,
    expected: &str,
  ) {
    let (mut app, _, _, wakes) = rig(blocked, manifest, |_| {}, seen);

    app.press("about-update");

    until(&mut app, &wakes, |app| {
      matches!(app.state().updates, Updates::Refused(_))
    });

    app.says(expected).says("Download");

    let state = &mut app.runtime.state;

    state.preferences.update_check = UpdateCheck::Manual;
    state.releases = Some(Arc::new(Canned(Some(version("1.3.0")))));

    state.check(0);

    app.poll();

    assert_eq!(app.state().updates, Updates::Checked);

    app.says("Update 1.3.0 available.");
  }

  let (mut app, installed, mut payload, wakes) = rig(
    None,
    Manifest::signed(Some(&SEED), 2, "1.3.0"),
    |_| {},
    Some(1),
  );

  app.says("Update 1.3.0 available.").press("about-update");

  payload.write_all(b"f").unwrap();

  until(&mut app, &wakes, |app| {
    app.state().updates
      == Updates::Downloading {
        percent: Some(33),
        version: version("1.3.0"),
      }
  });

  app
    .says("Downloading 1.3.0… 33%")
    .says("Cancel")
    .press("about-update");

  drop(payload);

  until(&mut app, &wakes, |app| {
    app.state().updates == Updates::Checked
  });

  app.says("Update 1.3.0 available.").press("about-update");

  until(&mut app, &wakes, |app| {
    app.state().updates == Updates::Ready(version("1.3.0"))
  });

  app
    .says("1.3.0 is ready.")
    .says("Restart to update")
    .press("about-update")
    .says("Restarting into 1.3.0…");

  until(&mut app, &wakes, |app| app.runtime.shell_request.is_some());

  assert!(installed.load(atomic::Ordering::Relaxed));

  let (mut app, installed, mut payload, wakes) = rig(
    None,
    Manifest::signed(Some(&SEED), 1, "1.3.0"),
    scene::demo,
    None,
  );

  app.press("about-update");

  payload.write_all(b"foo").unwrap();

  drop(payload);

  until(&mut app, &wakes, |app| {
    app.state().updates == Updates::Ready(version("1.3.0"))
  });

  app
    .requests([Request::Command(Command::Machine)])
    .press("about-update")
    .says("Restart and stop 3 running conversations?")
    .press("restart-cancel")
    .absent("restart-dialog")
    .says("1.3.0 is ready.")
    .press("about-update")
    .press("restart-confirm")
    .says("Restarting into 1.3.0…");

  until(&mut app, &wakes, |app| app.runtime.shell_request.is_some());

  assert!(installed.load(atomic::Ordering::Relaxed));

  let (mut app, installed, payload, wakes) = rig(
    None,
    Manifest::signed(Some(&SEED), 1, "1.3.0"),
    |_| {},
    None,
  );

  app
    .press("about-update")
    .says("Downloading 1.3.0…")
    .press("about-update")
    .says("Update 1.3.0 available.")
    .press("about-update")
    .says("Downloading 1.3.0…");

  drop(payload);

  until(&mut app, &wakes, |app| {
    app.state().updates == Updates::Ready(version("1.3.0"))
  });

  installed.store(true, atomic::Ordering::Relaxed);

  app.press("about-update");

  until(&mut app, &wakes, |app| {
    matches!(app.state().updates, Updates::Refused(_))
  });

  app
    .says("The update could not be installed: foo.")
    .says("Download");

  let (mut app, installed, mut payload, wakes) = rig(
    None,
    Manifest::signed(Some(&SEED), 1, "1.3.0"),
    |_| {},
    None,
  );

  app.press("about-update");

  payload.write_all(b"foo").unwrap();

  drop(payload);

  until(&mut app, &wakes, |app| {
    app.state().updates == Updates::Ready(version("1.3.0"))
  });

  app.runtime.state.updater.as_mut().unwrap().quit();

  assert!(!installed.load(atomic::Ordering::Relaxed));

  refused(
    None,
    Manifest::signed(None, 1, "1.3.0"),
    None,
    "The update could not be installed: manifest is missing required Ed25519 \
     signature.",
  );

  refused(
    None,
    Manifest::signed(Some(&[2; 32]), 1, "1.3.0"),
    None,
    "The update could not be installed: Ed25519 signature verification \
     failed against all trusted public keys.",
  );

  refused(
    None,
    Manifest::signed(Some(&SEED), 1, "1.3.0"),
    Some(2),
    "The update could not be installed: release sequence rollback rejected \
     (1 < 2).",
  );

  refused(
    Some("foo"),
    Manifest::signed(Some(&SEED), 1, "1.3.0"),
    None,
    "foo",
  );

  case(Install::Direct, Mode::Live, true);
  case(Install::Direct, Mode::Scene, false);
  case(Install::Homebrew, Mode::Live, false);
  case(Install::Cargo, Mode::Live, false);
}

#[test]
fn persist_keymap() {
  #[track_caller]
  fn kept(mut state: State, path: &Utf8Path) {
    let json = std::fs::read_to_string(path).unwrap();

    state.bind(Action::OpenUsage, Binding::Default);

    state.bind(Action::OpenInbox, Binding::Unassigned);

    state.persist_keymap();

    assert_eq!(std::fs::read_to_string(path).unwrap(), json);
  }

  let dir = TempDir::new().unwrap();

  let path = Utf8Path::from_path(dir.path()).unwrap().join("foo.json");

  let mut saved = State::new();

  saved.restore_keymap(path.clone());

  saved.persist_keymap();

  assert!(!path.exists());

  saved.bind(Action::ToggleSidebar, Binding::Key(Chord::command('e')));

  saved.bind(Action::OpenUsage, Binding::Unassigned);

  saved.persist_keymap();

  assert_eq!(
    std::fs::read_to_string(&path).unwrap(),
    indoc! {r#"
      {
        "open-usage": null,
        "toggle-sidebar": "mod+e"
      }
    "#},
  );

  let mut restored = State::new();

  restored.restore_keymap(path.clone());

  assert_eq!(restored.keymap, saved.keymap);

  let mut demo = State::new();

  demo.mode = Mode::Demo;

  demo.restore_keymap(path.clone());

  assert_eq!(demo.keymap, saved.keymap);

  kept(demo, &path);

  std::fs::write(&path, r#"{"foo": null}"#).unwrap();

  let mut unknown = State::new();

  unknown.restore_keymap(path.clone());

  unknown.persist_keymap();

  assert_eq!(unknown.keymap.problems, ["unknown command `foo`"]);

  assert_eq!(std::fs::read_to_string(&path).unwrap(), r#"{"foo": null}"#);

  unknown.bind(Action::OpenUsage, Binding::Unassigned);

  unknown.persist_keymap();

  assert_eq!(unknown.keymap.problems, Vec::<String>::new());

  assert_eq!(
    std::fs::read_to_string(&path).unwrap(),
    indoc! {r#"
      {
        "open-usage": null
      }
    "#},
  );

  std::fs::write(&path, "foo").unwrap();

  let mut broken = State::new();

  broken.error = Some("bar".into());

  broken.restore_keymap(path.clone());

  assert_eq!(broken.keymap, Keymap::default());

  assert_eq!(
    broken.error,
    Some(format!(
      "bar\nfailed to parse keybindings `{path}`; keybindings will not be saved"
    )),
  );

  kept(broken, &path);
}

#[test]
fn persist_drafts() {
  let dir = TempDir::new().unwrap();

  let path = Utf8Path::from_path(dir.path()).unwrap().join("foo.json");

  let mut saved = State::new();

  scene::demo(&mut saved);

  let thread = saved.thread().unwrap();

  saved.restore_drafts(path.clone());

  assert!(!saved.persist_drafts(0));

  saved.composed_mut().text = TextEdit::new("fo");

  let attachment = "/bar".parse::<Attachment>().unwrap();

  saved.attach(saved.selection, [attachment.clone()]);

  let comment = comment("baz");

  saved.review_mut(thread).comments.push(comment.clone());

  assert!(saved.persist_drafts(0));

  saved.composed_mut().fresh = true;

  saved.composed_mut().text = TextEdit::new("foo");

  assert!(saved.persist_drafts(200));

  assert!(saved.persist_drafts(499));

  assert!(!path.exists());

  assert!(!saved.persist_drafts(500));

  assert_eq!(
    std::fs::read_to_string(&path).unwrap(),
    formatdoc! {r#"
      {{
        "comments": {{
          "{thread}": [
            {{
              "id": "{}",
              "quote": {{
                "before": false,
                "lines": [
                  {{
                    "kind": "added",
                    "line": 1,
                    "text": "```"
                  }},
                  {{
                    "kind": "added",
                    "line": 2,
                    "text": "bar"
                  }}
                ],
                "path": "foo.md",
                "scope": "changes"
              }},
              "text": "baz"
            }}
          ]
        }},
        "hero": null,
        "threads": {{
          "{thread}": {{
            "attachments": [
              "/bar"
            ],
            "fresh": true,
            "text": "foo"
          }}
        }}
      }}
    "#, comment.id},
  );

  saved.select(Selection::None);

  saved.composed_mut().text = TextEdit::new("baz");

  saved.drafts.insert(
    DraftKey::Thread(ThreadId::generate()),
    Draft::from(Prompt {
      attachments: Vec::new(),
      fresh: false,
      text: "qux".into(),
    }),
  );

  saved.quit(&mut Tx::default());

  let mut restored = State::new();

  restored.restore_drafts(path.clone());

  restored.deliver(Event::ThreadDeleted {
    id: ThreadId::generate(),
  });

  restored.model = saved.model.clone();

  assert_eq!(restored.composed().text.text, "baz");

  restored.receive(Message::Connected(Arc::new(Foo)), 0);

  restored.select(Selection::Thread(thread));

  assert_eq!(restored.composed().text.text, "foo");

  assert_eq!(restored.composed().attachments, [attachment]);

  assert_eq!(restored.composed().review.comments, [comment]);

  assert_eq!(
    restored.drafts.keys().copied().collect::<Vec<DraftKey>>(),
    [DraftKey::Hero, DraftKey::Thread(thread)],
  );

  std::fs::write(&path, "foo").unwrap();

  let mut broken = State::new();

  broken.restore_drafts(path.clone());

  broken.composed_mut().text = TextEdit::new("bar");

  broken.quit(&mut Tx::default());

  assert_eq!(std::fs::read_to_string(&path).unwrap(), "foo");

  assert_eq!(
    broken.error,
    Some(format!(
      "failed to parse drafts `{path}`; drafts will not be saved"
    )),
  );
}

#[test]
fn sweep() {
  let dir = TempDir::new().unwrap();

  let data = Utf8Path::from_path(dir.path()).unwrap();

  let attachments = Attachments::open(data).unwrap();

  let [draft, run, saved, unused] =
    [(); 4].map(|()| attachments.save("foo", b"bar").unwrap());

  let mut state = State::new();

  scene::demo(&mut state);

  let id = RunId::generate();

  state
    .model
    .apply(&Event::RunQueued {
      attachments: vec![run.clone()],
      fresh: false,
      id,
      origin: Origin::User,
      prompt: String::new(),
      steer: false,
      thread: state.thread().unwrap(),
    })
    .unwrap();

  state.edit_queued(id);

  *state.composed_mut() = Draft::default();

  state.attach(state.selection, [draft.clone()]);

  let path = data.join("baz");

  state.restore_drafts(path.clone());

  state.attachments = Some(attachments);

  Drafts {
    comments: BTreeMap::new(),
    hero: Some(Prompt {
      attachments: vec![saved.clone()],
      ..Prompt::default()
    }),
    threads: BTreeMap::new(),
  }
  .save(&path)
  .unwrap();

  for (error, expected) in [(Some("qux".into()), true), (None, false)] {
    state.connection = Connection::Booting(Boot::Connecting);

    state.error = error;

    state.receive(Message::Connected(Arc::new(Foo)), i64::MAX);

    assert_eq!(
      [&draft, &run, &saved, &unused].map(|kept| kept.path().exists()),
      [true, true, true, expected],
    );
  }
}

#[test]
fn pin() {
  let mut state = State::new();

  scene::demo(&mut state);

  let recording = Recording::new(&mut state);

  let (thread, _) = *state.recent(Shelf::Active).last().unwrap();

  state.triage(Bulk::Pin, &[thread]);

  state
    .model
    .apply(&Event::ThreadPinned { id: thread })
    .unwrap();

  assert_eq!(state.recent(Shelf::Active)[0].0, thread);

  state.triage(Bulk::Unpin, &[thread]);

  recording.requests([
    Request::Command(Command::PinThread {
      pinned: true,
      thread,
    }),
    Request::Command(Command::PinThread {
      pinned: false,
      thread,
    }),
  ]);
}

#[test]
fn question() {
  let mut state = State::new();

  scene::question(&mut state);

  let recording = Recording::new(&mut state);

  let thread = state.thread().unwrap();

  let (question, _) = state.question(thread).unwrap();

  assert_eq!(state.approval(), None);

  assert!(!state.pick(thread, 3));

  assert!(state.pick(thread, 1));

  recording.requests([Request::Command(Command::Resolve {
    approval: question,
    response: ApprovalResponse::Selected {
      option: "7272".into(),
    },
  })]);

  let mut state = State::new();

  scene::question_input(&mut state);

  let recording = Recording::new(&mut state);

  let thread = state.thread().unwrap();

  let (question, _) = state.question(thread).unwrap();

  state.review_mut(thread).comments.push(comment("bar"));

  state.composed_mut().text = TextEdit::new("foo");

  state.submit(state.selection, false, &mut Tx::default());

  assert_eq!(state.composed().text.text, "");

  assert_eq!(state.review(thread).comments.len(), 1);

  let answer = Command::Resolve {
    approval: question,
    response: ApprovalResponse::Answered { text: "foo".into() },
  };

  recording.requests([Request::Command(answer.clone())]);

  state.receive(
    Message::Reply {
      command: answer,
      result: Err("bar".into()),
    },
    0,
  );

  assert_eq!(state.composed().text.text, "foo");

  state.receive(Message::Disconnected, 0);

  state.submit(state.selection, false, &mut Tx::default());

  assert_eq!(state.composed().text.text, "foo");

  let mut state = State::new();

  scene::question_input(&mut state);

  let thread = state.thread();

  let (question, _) = state.question(thread.unwrap()).unwrap();

  state.select(Selection::None);

  state.composed_mut().text = TextEdit::new("foo");

  state.select(Selection::Inbox);

  state.cursor = thread;

  assert_eq!(state.composed().text.text, "");

  state.composed_mut().text = TextEdit::new("bar");

  state.deliver(Event::SessionEnded {
    id: state.model.approvals()[&question].session,
  });

  assert_ne!(state.composed().text.text, "bar");

  state.select(Selection::Thread(thread.unwrap()));

  assert_eq!(state.composed().text.text, "bar");

  state.select(Selection::None);

  assert_eq!(state.composed().text.text, "foo");

  let mut state = State::new();

  scene::approval(&mut state);

  assert_eq!(state.question(state.thread().unwrap()), None);

  assert_ne!(state.approval(), None);
}

#[test]
fn quote() {
  let mut state = State::new();

  let thread = ThreadId::generate();

  state.quote(thread, "foo\n\nbar  \n");

  assert_eq!(
    state.draft_in(Selection::Thread(thread)).text.text,
    "> foo\n>\n> bar\n\n"
  );

  state.draft_in_mut(Selection::Thread(thread)).text = TextEdit::new(" baz ");

  state.quote(thread, "foo");

  assert_eq!(
    state.draft_in(Selection::Thread(thread)).text.text,
    "> foo\n\nbaz"
  );
}

#[test]
fn rename() {
  let mut state = State::new();

  scene::demo(&mut state);

  let recording = Recording::new(&mut state);

  let thread = state.thread().unwrap();

  let mut tx = Tx::default();

  state.rename(thread, Place::Sidebar, &mut tx);

  assert_eq!(
    state
      .renaming(thread, Place::Sidebar)
      .map(TextEdit::selected),
    Some("Port sidebar to SplitView"),
  );

  state.commit_rename();

  state.rename(thread, Place::Header, &mut tx);

  state.renaming.as_mut().unwrap().title = TextEdit::new(" foo ");

  state.commit_rename();

  state.rename(thread, Place::Header, &mut tx);

  state.renaming.as_mut().unwrap().title = TextEdit::new(" ");

  state.commit_rename();

  assert!(state.renaming.is_none());

  assert_eq!(
    state.error.as_deref(),
    Some("Thread title cannot be empty."),
  );

  recording.requests([Request::Command(Command::RenameThread {
    thread,
    title: "foo".into(),
  })]);
}

#[test]
fn resize() {
  let mut state = State::new();

  let mut resize = |divider: Divider, width: f32| {
    state.resizing = Some(divider);

    match divider {
      Divider::Inspector => state.resize_inspector(width, 1440.0),
      Divider::Sidebar => state.resize_sidebar(width, 1440.0),
    }

    (
      state.preferences.sidebar,
      state.preferences.sidebar_width,
      state.preferences.inspector_width,
      state.resizing,
    )
  };

  assert_eq!(
    resize(Divider::Sidebar, 100.0),
    (Visibility::Shown, 208.0, 540.0, Some(Divider::Sidebar)),
  );

  assert_eq!(
    resize(Divider::Sidebar, 1000.0),
    (Visibility::Shown, 800.0, 540.0, Some(Divider::Sidebar)),
  );

  assert_eq!(
    resize(Divider::Sidebar, 300.0),
    (Visibility::Shown, 300.0, 540.0, Some(Divider::Sidebar)),
  );

  assert_eq!(
    resize(Divider::Inspector, 100.0),
    (Visibility::Shown, 300.0, 360.0, Some(Divider::Inspector)),
  );

  assert_eq!(
    resize(Divider::Inspector, 1200.0),
    (Visibility::Shown, 300.0, 779.0, Some(Divider::Inspector)),
  );

  assert_eq!(
    resize(Divider::Sidebar, 52.0),
    (Visibility::Shown, 208.0, 779.0, Some(Divider::Sidebar)),
  );

  assert_eq!(
    resize(Divider::Sidebar, 51.0),
    (Visibility::Hidden, 208.0, 779.0, None),
  );

  assert_eq!(
    resize(Divider::Inspector, 1200.0),
    (Visibility::Hidden, 208.0, 1008.0, Some(Divider::Inspector)),
  );

  assert_eq!(state.fit_sidebar(800.0), 208.0);
}

#[test]
fn retry() {
  let mut state = State::new();

  scene::demo(&mut state);

  let thread = state.thread().unwrap();

  let (completed, _) = state
    .model
    .runs_of(thread)
    .find(|(_, run)| matches!(run.state, RunState::Completed { .. }))
    .unwrap();

  state.retry(thread, completed);

  assert_eq!(state.error, None);

  let mut state = State::new();

  scene::failed(&mut state);

  let thread = state.thread().unwrap();

  let (failed, _) = state.model.last_run(thread).unwrap();

  state.retry(thread, failed);

  assert_eq!(state.error.as_deref(), Some(OFFLINE));

  let recording = Recording::new(&mut state);

  let fresh = RunId::generate();

  for event in [
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: true,
      id: fresh,
      origin: Origin::User,
      prompt: "foo".into(),
      steer: false,
      thread,
    },
    Event::RunFailed {
      id: fresh,
      message: "bar".into(),
      transcript: Transcript::default(),
    },
  ] {
    state.model.apply(&event).unwrap();
  }

  state.retry(thread, fresh);

  recording.requests([Request::Command(Command::Send {
    attachments: Vec::new(),
    harness: Some(state.active(state.selection)),
    mode: SendMode::Fresh,
    text: "foo".parse().unwrap(),
    thread,
  })]);
}

#[test]
fn stopping() {
  let mut state = State::new();

  scene::demo(&mut state);

  let run = state.running(state.thread().unwrap()).unwrap();

  state.stop(run, 0);

  assert_eq!(state.stopping, HashMap::new());

  state.stopping.insert(run, 0);

  assert!(state.stopping(run, STOP_TIMEOUT - 1));

  assert!(!state.stopping(run, STOP_TIMEOUT));

  assert!(!state.ignored(run, STOP_TIMEOUT - 1));

  assert!(state.ignored(run, STOP_TIMEOUT));

  state.receive(
    Message::Reply {
      command: Command::Stop { run },
      result: Err("foo".into()),
    },
    0,
  );

  assert_eq!(state.stopping, HashMap::new());

  state.stopping.insert(run, 0);

  state.deliver(Event::RunCompleted {
    id: run,
    stop_reason: StopReason::Cancelled,
    transcript: Transcript::default(),
  });

  assert_eq!(state.stopping, HashMap::new());
}

#[test]
fn submit() {
  let mut state = State::new();

  scene::hero(&mut state);

  state.composed_mut().text = TextEdit::new("foo");

  state.submit(state.selection, false, &mut Tx::default());

  assert_eq!(state.composed().text.text, "foo");

  assert_eq!(state.error.as_deref(), Some(OFFLINE));

  let mut state = State::new();

  scene::queued(&mut state);

  let recording = Recording::new(&mut state);

  let thread = state.thread().unwrap();

  let queued = state
    .queued(thread)
    .into_iter()
    .map(|(run, data)| (run, data.prompt.clone()))
    .collect::<Vec<(RunId, String)>>();

  let long = "a".repeat(PromptText::MAX + 1);

  state.composed_mut().text = TextEdit::new(&long);

  state.submit(state.selection, false, &mut Tx::default());

  assert_eq!(state.composed().text.text.len(), long.len());

  assert_eq!(
    state.error.as_deref(),
    Some("Message not sent: prompt is 120001 characters; the limit is 120000"),
  );

  for (text, follow_up, alternate) in [
    ("foo", FollowUp::Queue, false),
    ("bar", FollowUp::Queue, true),
    ("baz", FollowUp::Steer, true),
  ] {
    state.preferences.follow_up = follow_up;
    state.composed_mut().text = TextEdit::new(text);
    state.submit(state.selection, alternate, &mut Tx::default());
    assert_eq!(state.composed().text.text, "");
  }

  let attachment = "/foo".parse::<Attachment>().unwrap();

  state.attach(state.selection, [attachment.clone()]);

  state.submit(state.selection, false, &mut Tx::default());

  assert_eq!(state.composed().attachments, []);

  state.select(Selection::Automations);

  state.attach(state.selection, [attachment.clone()]);

  state.submit(state.selection, false, &mut Tx::default());

  assert_eq!(
    state.composed().attachments,
    std::slice::from_ref(&attachment),
  );

  state.select(Selection::Thread(thread));

  let comment = comment("foo");

  state.attach(state.selection, [attachment.clone()]);

  state.composed_mut().review.comments.push(comment.clone());

  state.composed_mut().text = TextEdit::new(" /Clear ");

  state.submit(state.selection, false, &mut Tx::default());

  assert!(state.fresh(state.selection));

  assert_eq!(state.composed().text.text, "");

  state.composed_mut().text = TextEdit::new("bob");

  state.submit(state.selection, true, &mut Tx::default());

  assert!(!state.fresh(state.selection));

  state.edit_queued(queued[1].0);

  state.composed_mut().text = TextEdit::new("/clear");

  state.submit(state.selection, false, &mut Tx::default());

  state.dequeue(queued[0].0);

  let send = |text: &str, mode: SendMode, attachments: Vec<Attachment>| {
    Request::Command(Command::Send {
      attachments,
      harness: Some(state.active(state.selection)),
      mode,
      text: text.parse().unwrap(),
      thread,
    })
  };

  recording.requests([
    send("foo", SendMode::Queue, Vec::new()),
    send("bar", SendMode::Steer, Vec::new()),
    send("baz", SendMode::Queue, Vec::new()),
    send("", SendMode::Steer, vec![attachment.clone()]),
    send(
      &format!("bob\n\n{comment}"),
      SendMode::Fresh,
      vec![attachment],
    ),
    Request::Command(Command::EditRun {
      attachments: Vec::new(),
      run: queued[1].0,
      text: "/clear".parse().unwrap(),
    }),
    Request::Command(Command::Cancel { run: queued[0].0 }),
  ]);

  assert_eq!(
    queued
      .into_iter()
      .map(|(_, prompt)| prompt)
      .collect::<Vec<String>>(),
    ["Also cover the empty log.", "Then write up the numbers."],
  );
}

#[test]
fn threads() {
  let mut state = State::new();

  scene::demo(&mut state);

  let titles = state
    .projects()
    .into_iter()
    .flat_map(|project| state.threads(project))
    .map(|(thread, status)| {
      (state.model.threads()[&thread].title.clone(), status)
    })
    .collect::<Vec<(String, Status)>>();

  assert_eq!(
    titles,
    [
      ("Fix flaky reconnect test".into(), Status::NeedsYou),
      ("Port sidebar to SplitView".into(), Status::Working),
      ("Bench log replay".into(), Status::Working),
      ("Profile replay allocations".into(), Status::Idle),
      ("Write release notes".into(), Status::Unread),
      ("Tidy error types".into(), Status::Idle),
      ("Fix og images".into(), Status::Failed),
      ("Migrate blog to markdown".into(), Status::Stopped),
    ],
  );

  let (tidy, project) = state
    .model
    .threads()
    .iter()
    .find(|(_, thread)| thread.title == "Tidy error types")
    .map(|(id, thread)| (*id, thread.project))
    .unwrap();

  let (child, session) = (ThreadId::generate(), SessionId::generate());

  for event in [
    Event::ThreadCreated {
      id: child,
      parent: Some(tidy),
      pending: false,
      project,
      title: "foo".into(),
      worktree: "/foo".into(),
    },
    Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: state.active(state.selection),
      id: session,
      native: None,
      since: None,
      thread: child,
    },
    Event::RunStarted {
      id: RunId::generate(),
      prompt: "foo".into(),
      session,
    },
    Event::ApprovalRequested {
      detail: ToolDetail::default(),
      id: ApprovalId::generate(),
      input: false,
      options: Vec::new(),
      session,
      title: "bar".into(),
    },
  ] {
    state.model.apply(&event).unwrap();
  }

  assert_eq!(
    state
      .threads(project)
      .into_iter()
      .take(3)
      .map(|(thread, status)| {
        (state.model.threads()[&thread].title.clone(), status)
      })
      .collect::<Vec<(String, Status)>>(),
    [
      ("Fix flaky reconnect test".into(), Status::NeedsYou),
      ("Tidy error types".into(), Status::Idle),
      ("foo".into(), Status::NeedsYou),
    ],
  );

  assert_eq!(state.attention(), 2);
}

#[test]
fn rows() {
  #[track_caller]
  fn case(state: &State, expected: &[&str]) {
    assert_eq!(
      state
        .rows()
        .into_iter()
        .map(|row| match row {
          Row::Project {
            collapsed,
            hidden,
            id,
          } => format!(
            "{} {collapsed} {hidden:?}",
            state.model.projects()[&id].name,
          ),
          Row::Thread(thread, _) =>
            state.model.threads()[&thread].title.clone(),
        })
        .collect::<Vec<String>>(),
      expected,
    );
  }

  let mut state = State::new();

  scene::demo(&mut state);

  case(
    &state,
    &[
      "mikage false []",
      "Tidy error types",
      "Write release notes",
      "Bench log replay",
      "Profile replay allocations",
      "Fix flaky reconnect test",
      "Port sidebar to SplitView",
      "site false []",
      "Migrate blog to markdown",
      "Fix og images",
    ],
  );

  let titled = |state: &State, title: &str| {
    state
      .model
      .threads()
      .iter()
      .find(|(_, thread)| thread.title == title)
      .map(|(id, thread)| (*id, thread.project))
      .unwrap()
  };

  let (og, site) = titled(&state, "Fix og images");

  state.model.apply(&Event::ThreadPinned { id: og }).unwrap();

  state.fold(site);

  let (main, mikage) = titled(&state, "Port sidebar to SplitView");

  state.fold(mikage);

  case(
    &state,
    &[
      "Fix og images",
      "mikage true [Idle, Unread, Working, Idle, NeedsYou]",
      "Port sidebar to SplitView",
      "site true [Stopped]",
    ],
  );

  assert_eq!(state.numbered(1), Some(main));

  state.fold(mikage);

  state.preferences.grouping = Grouping::Flat;

  assert_eq!(
    state.rows(),
    state
      .recent(Shelf::Active)
      .into_iter()
      .map(|(thread, status)| Row::Thread(thread, status))
      .collect::<Vec<Row>>(),
  );

  assert_eq!(state.preferences.collapsed_projects, BTreeSet::from([site]));

  state.scope_sidebar(Some(site));

  case(&state, &["Fix og images", "Migrate blog to markdown"]);

  let (foo, bar) = (ThreadId::generate_at(0), ThreadId::generate_at(0));

  for (id, parent, title) in [(foo, None, "foo"), (bar, Some(foo), "bar")] {
    state
      .model
      .apply(&Event::ThreadCreated {
        id,
        parent,
        pending: false,
        project: site,
        title: title.into(),
        worktree: "/foo".into(),
      })
      .unwrap();
  }

  let shelf = |state: &State, shelf| {
    state
      .recent(shelf)
      .into_iter()
      .map(|(thread, _)| state.model.threads()[&thread].title.clone())
      .collect::<Vec<String>>()
  };

  state.model.apply(&Event::ThreadClosed { id: bar }).unwrap();

  case(
    &state,
    &["Fix og images", "Migrate blog to markdown", "foo"],
  );

  assert_eq!(shelf(&state, Shelf::Settled), ["bar"]);

  state
    .model
    .apply(&Event::ThreadReopened { id: bar })
    .unwrap();

  state.model.apply(&Event::ThreadClosed { id: foo }).unwrap();

  state.preferences.grouping = Grouping::Project;

  state.fold(site);

  case(
    &state,
    &[
      "Fix og images",
      "site false []",
      "Migrate blog to markdown",
      "bar",
    ],
  );

  assert_eq!(shelf(&state, Shelf::Settled), ["foo"]);

  state
    .model
    .apply(&Event::ThreadReopened { id: foo })
    .unwrap();

  state
    .model
    .apply(&Event::ThreadSnoozed {
      id: bar,
      until: Timestamp::from(1),
    })
    .unwrap();

  assert_eq!(shelf(&state, Shelf::Snoozed), ["bar"]);
}

#[test]
fn catalog() {
  let mut state = State::new();

  let harness = "foo".parse::<HarnessName>().unwrap();

  let option = |current: &str| ConfigOption {
    category: None,
    current: current.into(),
    id: "bar".into(),
    name: "baz".into(),
    values: Vec::new(),
  };

  assert_eq!(state.catalog(&harness), []);

  state
    .model
    .apply(&Event::HarnessProbed {
      harness: harness.clone(),
      probe: Probe {
        account: None,
        auth: Vec::new(),
        message: None,
        options: vec![option("foo")],
        status: ProbeStatus::Ready,
        support: None,
        version: None,
      },
    })
    .unwrap();

  assert_eq!(state.catalog(&harness), [option("foo")]);

  state.configure(state.selection, "bar".into(), "baz".into());

  let picker = Picker {
    rail: Rail::Harness(harness.clone()),
    ..Picker::new(state.selection)
  };

  assert_eq!(
    state.browsing(&picker),
    (harness.clone(), [option("foo")].as_slice(), BTreeMap::new()),
  );

  let project = ProjectId::generate();

  let thread = ThreadId::generate();

  let session = SessionId::generate();

  for event in [
    Event::ProjectCreated {
      id: project,
      name: "foo".into(),
      root: "/foo".into(),
    },
    Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: false,
      project,
      title: "foo".into(),
      worktree: "/foo".into(),
    },
    Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: harness.clone(),
      id: session,
      native: None,
      since: None,
      thread,
    },
    Event::SessionConfigured {
      id: session,
      options: vec![option("qux")],
    },
  ] {
    state.model.apply(&event).unwrap();
  }

  assert_eq!(state.catalog(&harness), [option("qux")]);
}

#[test]
fn options() {
  let mut state = State::new();

  let project = ProjectId::generate();

  let thread = ThreadId::generate();

  let session = SessionId::generate();

  let option = ConfigOption {
    category: None,
    current: "foo".into(),
    id: "bar".into(),
    name: "baz".into(),
    values: Vec::new(),
  };

  for event in [
    Event::ProjectCreated {
      id: project,
      name: "foo".into(),
      root: "/foo".into(),
    },
    Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: false,
      project,
      title: "foo".into(),
      worktree: "/foo".into(),
    },
    Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: state.active(state.selection),
      id: session,
      native: None,
      since: None,
      thread,
    },
    Event::SessionConfigured {
      id: session,
      options: vec![option.clone()],
    },
  ] {
    state.model.apply(&event).unwrap();
  }

  state.configure(state.selection, "bar".into(), "qux".into());

  assert_eq!(
    state.options(state.selection),
    (
      [option.clone()].as_slice(),
      [("bar".into(), "qux".into())].into()
    ),
  );

  let harness = state.active(state.selection);

  for (project, option, value) in [
    (None, "bar", "saved"),
    (Some(project), "baz", "own"),
    (None, "qux", "kept"),
  ] {
    state
      .model
      .apply(&Event::SettingChanged {
        key: SettingKey::Option {
          harness: harness.clone(),
          option: option.into(),
        },
        scope: project.into(),
        value: Some(value.into()),
      })
      .unwrap();
  }

  state.selection = Selection::Project(project);

  state.configure(state.selection, "baz".into(), "picked".into());

  state.configure(state.selection, "qux".into(), "kept".into());

  assert_eq!(
    state.options(state.selection).1,
    [
      ("bar".into(), "qux".into()),
      ("baz".into(), "picked".into()),
      ("qux".into(), "kept".into()),
    ]
    .into(),
  );

  assert_eq!(
    state.unsaved(state.selection),
    [("bar", "qux"), ("baz", "picked")].map(|(option, value)| {
      mikage_protocol::Change {
        key: SettingKey::Option {
          harness: harness.clone(),
          option: option.into(),
        },
        scope: mikage_protocol::Scope::Global,
        value: Some(value.into()),
      }
    }),
  );

  let other = "other".parse::<HarnessName>().unwrap();

  state
    .model
    .apply(&Event::SettingChanged {
      key: SettingKey::Harness,
      scope: Some(project).into(),
      value: Some(other.to_string().into()),
    })
    .unwrap();

  assert_eq!(
    (
      state.active(state.selection),
      state.options(state.selection).1
    ),
    (other, BTreeMap::new())
  );
}

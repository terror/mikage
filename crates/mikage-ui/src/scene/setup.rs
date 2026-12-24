use super::*;

const SETUP: [&str; 2] = ["cargo fetch --locked", "npm ci --prefix www"];

pub(crate) fn add_project(s: &mut State) {
  demo(s);

  s.overlays.palette = Some(CommandPalette {
    page: Some(Page::Sources),
    ..CommandPalette::default()
  });
}

pub(crate) fn clone_project(s: &mut State) {
  demo(s);

  let mut form = AddProject::new(AddKind::Clone, &s.projects_folder());

  form.subject = TextEdit::new("https://example.com/acme/rocket.git");

  form.retarget();

  s.overlays.dialog = Some(Dialog::AddProject(form));
}

pub(crate) fn clones(s: &mut State) {
  hero(s);

  let (cloning, failed) = (CloneId::generate(), CloneId::generate());

  for event in [
    Event::CloneStarted {
      id: cloning,
      root: "~/src/rocket".into(),
      url: "https://example.com/acme/rocket.git".parse().unwrap(),
    },
    Event::CloneProgressed {
      id: cloning,
      percent: Some(40),
      stage: CloneStage::Receiving,
    },
    Event::CloneStarted {
      id: failed,
      root: "~/src/lander".into(),
      url: "https://example.com/acme/lander.git".parse().unwrap(),
    },
    Event::CloneFailed {
      id: failed,
      message: "fatal: repository 'https://example.com/acme/lander.git/' \
                not found"
        .into(),
    },
  ] {
    apply(s, &event);
  }

  s.cloned = s.projects_by_name().into_iter().skip(1).collect();
}

pub(crate) fn empty(s: &mut State) {
  builtins(s);

  for info in s.harnesses.clone() {
    apply(
      s,
      &Event::HarnessProbed {
        harness: info.name,
        probe: Probe::new(ProbeStatus::Missing),
      },
    );
  }
}

fn installing(thread: ThreadId) -> [(i64, Event); 3] {
  [
    (
      13_200,
      Event::WorktreeProgressed {
        stage: WorktreeStage::CheckingOut,
        thread,
      },
    ),
    (
      11_400,
      Event::WorktreePlanned {
        commands: SETUP.map(str::to_owned).into(),
        thread,
      },
    ),
    (
      11_400,
      Event::WorktreeSetup {
        command: SETUP[0].into(),
        thread,
      },
    ),
  ]
}

pub(crate) fn loading(s: &mut State) {
  s.connection = Connection::Booting(Boot::Starting);
}

pub(crate) fn new_project(s: &mut State) {
  demo(s);

  let mut form = AddProject::new(AddKind::New, &s.projects_folder());

  form.subject = TextEdit::new("rocket");

  s.overlays.dialog = Some(Dialog::AddProject(form));
}

fn preparing(
  s: &mut State,
  thread: ThreadId,
  stages: impl IntoIterator<Item = (i64, Event)>,
) {
  let now = unix_ms();

  let created = vec![
    (
      15 * SECOND,
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: true,
        project: named(s, "mikage").unwrap(),
        title: "Bump the toolchain".into(),
        worktree: "/data/worktrees/bump-the-toolchain".into(),
      },
    ),
    (
      15 * SECOND,
      prompted(
        id_at(now - 15 * SECOND),
        thread,
        "Bump the toolchain to the latest stable and fix what breaks.",
      ),
    ),
  ];

  for (ago, event) in created.into_iter().chain(stages) {
    s.model
      .apply_at(&event, Some(Timestamp::from(now - ago)))
      .unwrap();
  }

  s.select(Selection::Thread(thread));
}

pub(crate) fn remove_confirm(s: &mut State) {
  demo(s);
  s.overlays.dialog = named(s, "site")
    .map(|project| Dialog::Confirm(Confirm::RemoveProject(project)));
}

pub(crate) fn setup(s: &mut State) {
  let thread = populate(s).spare();

  preparing(
    s,
    thread,
    iter::once((
      14_600,
      Event::WorktreeProgressed {
        stage: WorktreeStage::Fetching,
        thread,
      },
    ))
    .chain(installing(thread)),
  );

  s.activity.set_tail(
    thread,
    [
      "Downloaded serde v1.0.228",
      "Downloaded tokio v1.48.0",
      "Downloaded 212 crates (38.4MiB) in 9.81s",
    ]
    .map(str::to_owned)
    .into(),
  );
}

pub(crate) fn setup_cancelled(s: &mut State) {
  let thread = populate(s).spare();

  preparing(
    s,
    thread,
    installing(thread)
      .into_iter()
      .chain([(3_000, Event::WorktreeCancelled { thread })]),
  );

  let (run, _) = s.model.last_run(thread).unwrap();

  apply(
    s,
    &Event::RunFailed {
      id: run,
      message: format!(
        "worktree for thread `{thread}` failed: setup was cancelled"
      ),
      transcript: Transcript::default(),
    },
  );
}

pub(crate) fn setup_failed(s: &mut State) {
  let thread = populate(s).spare();

  preparing(
    s,
    thread,
    installing(thread).into_iter().chain([(
      3_000,
      Event::WorktreeFailed {
        message: format!(
          "setup command `{}` failed with exit status: 101\nerror: failed \
           to get `serde` as a dependency of package `mikage`\nCaused by: \
           the lock file needs to be updated but --locked was passed",
          SETUP[0],
        ),
        thread,
      },
    )]),
  );
}

pub(crate) fn welcome(s: &mut State) {
  builtins(s);

  probes(s);
}

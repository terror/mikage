use super::*;

fn automated(s: &mut State) -> Demo {
  let demo = populate(s);

  let site = named(s, "site").unwrap();

  for event in demo::script::automations(demo.project, site, unix_ms()) {
    apply(s, &event);
  }

  s.select(Selection::Automations);

  demo
}

pub(crate) fn automation_setup(s: &mut State) {
  let mut demo = automated(s);

  let project = named(s, "mikage").unwrap();

  let request = Example::Commits.text();

  let (thread, session) = thread(s, demo.spare(), project, request, None);

  Turn::new(
    session,
    &AutomationDraft::setup(
      request,
      &s.model.settings().harness(Some(project)),
      &BTreeMap::new(),
    ),
    2 * MINUTE,
  )
  .completed(
    MINUTE,
    vec![
      tool(ToolCallStatus::Completed, "create_automation"),
      message(
        "Done. “Summarise yesterday's commits” runs on weekdays at 9:00 AM \
         server time and posts in this thread. Tell me here to change it; \
         pause or delete it from Scheduled.",
      ),
    ],
  )
  .play(s, unix_ms());

  s.select(Selection::Thread(thread));
}

pub(crate) fn automation_thread(s: &mut State) {
  automation_setup(s);

  let Selection::Thread(thread) = s.selection else {
    return;
  };

  let now = unix_ms();

  let session = session(s, thread);

  let spec = AutomationSpec {
    config: BTreeMap::new(),
    harness: s.model.sessions()[&session].harness.clone(),
    project: s.model.threads()[&thread].project,
    prompt: "Summarise yesterday's commits on master in a few bullets.".into(),
    schedule: Schedule::Cron {
      expression: "0 9 * * 1-5".parse().unwrap(),
    },
    title: "Summarise yesterday's commits".into(),
  };

  let automation = AutomationId::generate();

  apply(
    s,
    &Event::AutomationCreated {
      id: automation,
      next: spec.schedule.next(Timestamp::from(now), &Utc),
      spec: spec.clone(),
      thread: Some(thread),
    },
  );

  let run = Turn::new(session, &spec.prompt, MINUTE)
    .origin(Origin::Automation { automation })
    .completed(
      30 * SECOND,
      vec![message(
        "- Lay the app out for phones and size the site's demo for them\n\
         - Glide transcript folds open and shut\n\
         - Set the app icon once the first frame is ready",
      )],
    )
    .play(s, now);

  apply(
    s,
    &Event::AutomationTriggered {
      id: automation,
      next: spec.schedule.next(Timestamp::from(now), &Utc),
      run,
      thread,
    },
  );
}

pub(crate) fn automations(s: &mut State) {
  automated(s);
}

pub(crate) fn automations_empty(s: &mut State) {
  populate(s);

  s.select(Selection::Automations);
}

pub(crate) fn automations_picker(s: &mut State) {
  automations(s);

  s.open_popover(Popover::Picker(Picker::new(s.selection)));
}

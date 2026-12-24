use super::*;

pub(crate) fn defaults(s: &mut State) {
  picker(s);
  s.choose_model(
    s.selection,
    "codex".parse().unwrap(),
    "model".into(),
    "gpt-6.2-sol".into(),
  );
}

pub(crate) fn drafts(s: &mut State) {
  demo(s);

  for key in [
    DraftKey::Hero,
    DraftKey::Thread(titled(s, "Tidy error types")),
  ] {
    s.drafts.entry(key).or_default().text =
      TextEdit::new("Keep the old names as aliases.");
  }
}

pub(crate) fn hero(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Project(demo.project));
}

pub(crate) fn linked_draft(s: &mut State) {
  hero(s);

  s.composed_mut().text = TextEdit::new("Keep the old names as aliases.");

  s.linked = Some(Linked::Waiting(
    "Write release notes for the next version".parse().unwrap(),
  ));
}

pub(crate) fn linked_prompt(s: &mut State) {
  hero(s);

  s.composed_mut().text =
    TextEdit::new("Write release notes for the next version");

  s.linked = Some(Linked::Placed(2));
}

pub(crate) fn paused(s: &mut State) {
  queued(s);

  let thread = s.thread().unwrap();

  let run = s.running(thread).unwrap();

  apply(
    s,
    &Event::RunCompleted {
      id: run,
      stop_reason: StopReason::Cancelled,
      transcript: Transcript::default(),
    },
  );

  apply(s, &Event::QueuePaused { thread });

  s.composed_mut().text = TextEdit::default();
}

pub(crate) fn permissions(s: &mut State) {
  hero(s);
  s.open_popover(Popover::Permissions);
}

pub(crate) fn picker(s: &mut State) {
  let demo = populate(s);

  let models = demo::script::config(
    ("model", Category::Model, "Model"),
    "opus",
    &[
      ("opus", "Claude Opus 5.5"),
      ("sonnet", "Claude Sonnet 5.5"),
      ("fable", "Claude Fable 5.2"),
      ("haiku", "Claude Haiku 5.5"),
      ("opus-5", "Claude Opus 5"),
      ("sonnet-5", "Claude Sonnet 5"),
    ],
  );

  let speed = demo::script::config(
    ("speed", Category::Speed, "Speed"),
    "standard",
    &[("standard", "Standard"), ("fast", "Fast")],
  );

  for (harness, models) in [("claude-code", Some(models)), ("codex", None)] {
    let harness = harness.parse::<HarnessName>().unwrap();

    let id = SessionId::generate();

    let mut options = demo::script::options(&harness);

    options.push(speed.clone());

    if let Some(models) = models {
      options[0] = models;
    }

    apply(
      s,
      &Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness,
        id,
        native: None,
        since: None,
        thread: demo.bench,
      },
    );

    apply(s, &Event::SessionConfigured { id, options });

    apply(s, &Event::SessionEnded { id });
  }

  s.select(Selection::Project(demo.project));

  s.open_popover(Popover::Picker(Picker::new(s.selection)));
}

pub(crate) fn picker_setup(s: &mut State) {
  picker(s);

  probes(s);

  s.open_popover(Popover::Picker(Picker {
    rail: Rail::Harness("codex".parse().unwrap()),
    ..Picker::new(s.selection)
  }));
}

pub(crate) fn placement(s: &mut State) {
  hero(s);
  list_branches(s, s.hero().unwrap());
  s.open_popover(Popover::Placement);
}

pub(crate) fn queued(s: &mut State) {
  let demo = populate(s);

  for (index, prompt) in
    ["Also cover the empty log.", "Then write up the numbers."]
      .into_iter()
      .enumerate()
  {
    apply(
      s,
      &prompted(
        id_at(unix_ms() - MINUTE + i64::try_from(index).unwrap()),
        demo.bench,
        prompt,
      ),
    );
  }

  s.select(Selection::Thread(demo.bench));

  s.composed_mut().text = TextEdit::new("Skip the warmup pass.");
}

pub(crate) fn queued_many(s: &mut State) {
  queued(s);

  let thread = s.thread().unwrap();

  for (index, prompt) in
    ["Check the numbers on a cold cache.", "Open a pull request."]
      .into_iter()
      .enumerate()
  {
    apply(
      s,
      &prompted(
        id_at(unix_ms() - MINUTE / 2 + i64::try_from(index).unwrap()),
        thread,
        prompt,
      ),
    );
  }

  s.composed_mut().text = TextEdit::default();
}

pub(crate) fn signed_out(s: &mut State) {
  hero(s);

  probe(
    s,
    mikage_protocol::Settings::HARNESS,
    ProbeStatus::Unauthenticated,
    Some("0.31.4"),
    None,
    None,
    None,
  );
}

pub(crate) fn slash(s: &mut State) {
  demo(s);

  let thread = titled(s, "Write release notes");

  s.select(Selection::Thread(thread));

  s.composed_mut().text = TextEdit::new("/re");
}

pub(crate) fn suggestion(s: &mut State) {
  fresh(s);

  s.composed_mut().fresh = false;

  let (run, _) = s.model.runs_of(s.thread().unwrap()).next_back().unwrap();

  apply(
    s,
    &Event::PromptSuggested {
      prompt: "Now test a log that ends mid-record.".into(),
      run,
    },
  );
}

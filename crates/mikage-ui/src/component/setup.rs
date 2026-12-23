use super::*;

const LINES: usize = 4;

fn duration(stage: &SetupStage, now: i64) -> Option<String> {
  let started = i64::from(stage.started?);

  match (stage.ended.map(i64::from), stage.status) {
    (Some(ended), _) => {
      let elapsed = (ended - started).max(0);

      Some(if elapsed < 10_000 {
        format!("{}.{}s", elapsed / 1000, elapsed % 1000 / 100)
      } else {
        Elapsed::between(started, ended).prose()
      })
    }
    (None, StageStatus::Running) => {
      Some(Elapsed::between(started, now).prose())
    }
    (None, _) => None,
  }
}

fn glyph(theme: &Theme, status: StageStatus) -> El {
  let p = theme.palette;

  let slot = |status| {
    el()
      .size(16.0, 16.0)
      .center()
      .child(status_glyph::status_glyph(theme, status))
  };

  match status {
    StageStatus::Cancelled => slot(Status::Stopped),
    StageStatus::Done => work::lane(&glyph::CHECK, p.ink_tertiary),
    StageStatus::Failed => work::lane(&glyph::CROSS, p.danger),
    StageStatus::Pending | StageStatus::Skipped => {
      work::lane(&glyph::CIRCLE_DASHED, p.ink_disabled)
    }
    StageStatus::Running => slot(Status::Working),
  }
}

fn header(theme: &Theme, thread: &Thread, checkout: bool, now: i64) -> El {
  let p = theme.palette;

  let (title, tone) = match (&thread.worktree_state, checkout) {
    (WorktreeState::Cancelled, _) => {
      ("Worktree setup cancelled", Some(p.ink_secondary))
    }
    (WorktreeState::Failed { .. }, false) => {
      ("Worktree setup failed", Some(p.danger))
    }
    (WorktreeState::Failed { .. }, true) => {
      ("Checkout could not be opened", Some(p.danger))
    }
    (
      WorktreeState::Adding
      | WorktreeState::Ready
      | WorktreeState::Removed
      | WorktreeState::Setup { .. },
      false,
    ) => ("Setting up worktree…", None),
    (
      WorktreeState::Adding
      | WorktreeState::Ready
      | WorktreeState::Removed
      | WorktreeState::Setup { .. },
      true,
    ) => ("Opening checkout…", None),
  };

  let label = match tone {
    Some(tone) => text(title).font(typography::BODY).color(tone),
    None => shimmer::shimmer(theme, "shimmer", title, typography::BODY),
  };

  let elapsed = thread.setup.started().map(|started| {
    Elapsed::between(
      started.into(),
      thread.setup.ended().map_or(now, i64::from),
    )
    .prose()
  });

  row()
    .key("setup-header")
    .w_full()
    .h(work::ROW)
    .gap(space::SPACE_2)
    .center_y()
    .child(row().grow(1.0).shrink().min_w(0.0).child(label))
    .children(elapsed.map(|elapsed| {
      text(elapsed)
        .font(typography::MONO_SM)
        .color(p.ink_tertiary)
        .nowrap()
    }))
}

pub(crate) fn setup(
  s: &State,
  theme: &Theme,
  id: ThreadId,
  now: i64,
) -> Option<El> {
  let p = theme.palette;

  let thread = s.model.threads().get(&id)?;

  let message = match &thread.worktree_state {
    WorktreeState::Adding
    | WorktreeState::Cancelled
    | WorktreeState::Setup { .. } => None,
    WorktreeState::Failed { message } => Some(message),
    WorktreeState::Ready | WorktreeState::Removed => return None,
  };

  let mut blocks = vec![
    (
      Block::Row,
      header(theme, thread, s.model.in_checkout(id), now),
    ),
    (Block::Rule, hairline(p.line).key("setup-rule")),
  ];

  for (index, data) in thread.setup.stages.iter().enumerate() {
    blocks.push((Block::Row, stage(theme, index, data, now)));

    if data.status == StageStatus::Running
      && let Some(lines) = s.tails.get(&id)
    {
      blocks.push((Block::Row, tail(theme, lines)));
    }
  }

  if let Some(message) = message {
    blocks.push((
      Block::Card,
      transcript::well(theme, "setup-error".into(), message.clone()),
    ));
  }

  if thread.worktree_state.pending() {
    blocks.push((
      Block::Card,
      row().child(
        Button::new("setup-cancel", "Cancel")
          .variant(ButtonVariant::Outline)
          .size(ButtonSize::Sm)
          .build(theme)
          .on_press(move |s: &mut State, tx: &mut Tx| {
            Action::CancelSetup.perform(Some(id), s, tx);
          }),
      ),
    ));
  }

  Some(
    col()
      .key("setup")
      .w_full()
      .label("Worktree setup")
      .motion(motion::SETTLE)
      .growth(GrowthSpec::default())
      .children(Block::stack(blocks)),
  )
}

fn stage(theme: &Theme, index: usize, stage: &SetupStage, now: i64) -> El {
  let p = theme.palette;

  let (label, font) = match &stage.kind {
    StageKind::Checkout => ("Check out files", typography::BODY),
    StageKind::Command { command } => (command.as_str(), typography::MONO),
    StageKind::Fetch => ("Fetch base branch", typography::BODY),
  };

  let label = line::flatten(label);

  let title = match stage.status {
    StageStatus::Running => shimmer::shimmer(theme, "shimmer", &label, font),
    StageStatus::Pending | StageStatus::Skipped => text(label.clone())
      .font(font)
      .color(p.ink_tertiary)
      .truncate_fade(),
    StageStatus::Cancelled | StageStatus::Done | StageStatus::Failed => {
      text(label.clone())
        .font(font)
        .color(p.ink_secondary)
        .truncate_fade()
    }
  };

  row()
    .key(format!("setup-stage-{index}"))
    .w_full()
    .h(work::ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .clip_y()
    .help(label)
    .child(glyph(theme, stage.status))
    .child(row().grow(1.0).shrink().min_w(0.0).child(title))
    .children(duration(stage, now).map(|duration| {
      text(duration)
        .font(typography::MONO_SM)
        .color(p.ink_tertiary)
        .nowrap()
    }))
}

fn tail(theme: &Theme, lines: &[String]) -> El {
  let p = theme.palette;

  let shown = &lines[lines.len().saturating_sub(LINES)..];

  let blank = iter::repeat_n("", LINES - shown.len());

  col()
    .key("setup-tail")
    .ml(22.0)
    .my(space::SPACE_1)
    .px(space::SPACE_2_5)
    .py(space::SPACE_2)
    .radius(radius::MD)
    .fill(p.surface_recessed)
    .box_shadow(shadow::well(p.line))
    .children(shown.iter().map(String::as_str).chain(blank).map(|line| {
      row().w_full().h(16.0).child(
        text(line.to_owned())
          .font(typography::MONO_SM)
          .color(p.ink_secondary)
          .truncate_fade()
          .shrink()
          .min_w(0.0),
      )
    }))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn tail() {
    let mut state = State::new();

    scene::setup(&mut state);

    let thread = state.thread().unwrap();

    assert!(Action::CancelSetup.available(Some(thread), &state));

    state.receive(
      Message::Notification(Notification::SetupTail(
        mikage_protocol::SetupTail {
          lines: vec!["foo".into()],
          thread,
        },
      )),
      0,
    );

    assert_eq!(state.tails[&thread], ["foo"]);

    state.deliver(Event::WorktreeCancelled { thread });

    assert_eq!(state.tails.get(&thread), None);

    assert!(!Action::CancelSetup.available(Some(thread), &state));
  }
}

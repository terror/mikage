use super::*;

const CAPTION: f32 = 160.0;

const DAY: i64 = 24 * 60 * 60 * 1000;

const STEP: f32 = 240.0;

const TIME: f32 = 56.0;

const WIDTH: f32 = 880.0;

fn ago(elapsed: i64) -> String {
  let minutes = elapsed / 60_000;

  if minutes < 1 {
    "now".into()
  } else if minutes < 60 {
    format!("{minutes}m")
  } else {
    format!("{}h", minutes / 60)
  }
}

pub(crate) fn fresh(s: &State, thread: ThreadId, now: i64) -> bool {
  s.last_run(thread)
    .and_then(|(run, _)| s.timings.get(&run))
    .and_then(|timing| timing.ended)
    .is_none_or(|ended| now - ended < DAY)
}

fn hint(theme: &Theme) -> El {
  let p = theme.palette;

  row()
    .key("inbox-hint")
    .w_full()
    .h(28.0)
    .px(space::SPACE_6)
    .center()
    .child(
      text("j k move · ↩ allow once · ⌘↩ always · ⌘⌫ reject · o open")
        .font(typography::CAPTION)
        .color(p.ink_tertiary),
    )
}

fn item(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  status: Status,
  chosen: bool,
  now: i64,
) -> El {
  let p = theme.palette;

  let data = &s.model.threads()[&thread];

  let project = s
    .model
    .projects()
    .get(&data.project)
    .map_or_else(String::new, |project| project.name.clone());

  let caption = row()
    .w(CAPTION)
    .gap(space::SPACE_1_5)
    .center_y()
    .children(data.harness.as_ref().map(|harness| {
      el()
        .key(format!("inbox-harness-{thread}"))
        .help(s.label(harness))
        .child(brand::mark(theme, harness, 12.0))
    }))
    .child(
      text(project)
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    );

  let run = s.last_run(thread);

  let (step, time) = match status {
    Status::NeedsYou => {
      let pending = s.pending(thread);
      (
        pending
          .map_or_else(String::new, |(_, approval)| approval.title.clone()),
        pending
          .and_then(|(id, _)| s.asked.get(&id))
          .map(|asked| Elapsed::between(*asked, now).clock()),
      )
    }
    Status::Working | Status::Unknown => (
      run
        .and_then(|(id, run)| {
          s.streams
            .get(&id)
            .unwrap_or(&run.transcript)
            .items()
            .iter()
            .rev()
            .find_map(|item| match item {
              Item::ToolCall { title, .. } => Some(title.clone()),
              _ => None,
            })
        })
        .unwrap_or_else(|| "Thinking".into()),
      run
        .and_then(|(id, _)| s.timings.get(&id))
        .map(|timing| timing.elapsed(now).clock()),
    ),
    _ => (
      status.word().to_owned(),
      run
        .and_then(|(id, _)| s.timings.get(&id))
        .and_then(|timing| timing.ended)
        .map(|ended| ago(now - ended)),
    ),
  };

  let step = if status == Status::Working {
    shimmer::shimmer(
      theme,
      &format!("inbox-step-{thread}"),
      &step,
      typography::UI,
    )
  } else {
    text(line::flatten(&step))
      .font(typography::UI)
      .color(p.ink_secondary)
  };

  row()
    .key(format!("inbox-{thread}"))
    .w_full()
    .h(36.0)
    .px(space::SPACE_2)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::SM)
    .fill(if chosen {
      p.fill_selected
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(if chosen {
      p.fill_selected
    } else {
      p.fill_hover
    })
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(status_glyph::status_glyph(theme, status))
    .child(
      text(line::flatten(&data.title))
        .font(typography::UI_STRONG)
        .color(p.ink)
        .truncate_fade()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .child(caption)
    .child(el().w(STEP).clip_x().child(step.truncate_fade()))
    .child(
      row().w(TIME).justify_end().children(time.map(|time| {
        text(time).font(typography::MONO_SM).color(p.ink_tertiary)
      })),
    )
    .on_press(move |s: &mut State| {
      if status == Status::NeedsYou {
        s.cursor = s
          .waiting()
          .iter()
          .position(|other| *other == thread)
          .unwrap_or_default();
      } else {
        s.select(Selection::Thread(thread));
      }
    })
}

pub(crate) fn inbox(s: &State, theme: &Theme, now: i64) -> El {
  let p = theme.palette;

  let board = s.board(now);

  if board.is_empty() {
    return quiet(theme);
  }

  let attended = s.attended();

  let sections = Lane::ALL.into_iter().filter_map(|lane| {
    let rows = board
      .iter()
      .filter(|(other, ..)| *other == lane)
      .collect::<Vec<&(Lane, ThreadId, Status)>>();

    if rows.is_empty() {
      return None;
    }

    Some(
      col()
        .key(format!("inbox-lane-{}", lane.rank()))
        .w_full()
        .gap(space::SPACE_0_5)
        .child(
          row()
            .gap(space::SPACE_2)
            .px(space::SPACE_2)
            .pb(space::SPACE_3)
            .center_y()
            .child(
              text(lane.title())
                .font(typography::TITLE)
                .color(p.ink_strong),
            )
            .child(
              text(rows.len().to_string())
                .font(typography::MONO_SM)
                .color(p.ink_tertiary),
            ),
        )
        .children(rows.into_iter().flat_map(|(_, thread, status)| {
          let chosen = lane == Lane::NeedsYou && attended == Some(*thread);

          let card =
            s.pending(*thread).filter(|_| chosen).map(|(id, approval)| {
              if State::asks(approval) {
                approval::question(s, theme, id, approval, true)
                  .my(space::SPACE_2)
                  .radius(radius::LG)
                  .border(1.0, p.line)
              } else {
                approval::approval(s, theme, id, approval).mt(space::SPACE_2)
              }
            });

          std::iter::once(item(s, theme, *thread, *status, chosen, now))
            .chain(card)
        })),
    )
  });

  col()
    .key("inbox")
    .w_full()
    .grow(1.0)
    .shrink()
    .min_h(0.0)
    .child(
      col()
        .w_full()
        .px(space::SPACE_6)
        .pt(space::SPACE_10)
        .pb(space::SPACE_6)
        .items_center()
        .child(
          col()
            .w_full()
            .max_w(WIDTH)
            .gap(space::SPACE_8)
            .children(sections),
        )
        .scroll(ScrollSpec::default())
        .grow(1.0)
        .shrink()
        .min_h(0.0),
    )
    .child(hint(theme))
}

fn quiet(theme: &Theme) -> El {
  let p = theme.palette;

  col()
    .w_full()
    .grow(1.0)
    .min_h(0.0)
    .px(space::SPACE_6)
    .items_center()
    .child(el().grow(38.0))
    .child(
      col()
        .key("quiet")
        .w_full()
        .max_w(420.0)
        .items_center()
        .child(logo::asleep(40.0, p.ink_strong, p.bg_page, p.logo_cheek))
        .child(
          text("All quiet.")
            .font(typography::TITLE)
            .color(p.ink_strong)
            .mt(space::SPACE_6),
        )
        .child(
          text("Nothing running, nothing waiting.")
            .font(typography::UI)
            .color(p.ink_secondary)
            .mt(space::SPACE_2),
        )
        .child(
          Button::new("quiet-new-thread", "New thread")
            .variant(ButtonVariant::Ghost)
            .keys(&["⌘", "N"])
            .build(theme)
            .mt(space::SPACE_6)
            .on_press(|s: &mut State, tx: &mut Tx| {
              Action::NewThread.perform(s, tx);
            }),
        ),
    )
    .child(el().grow(62.0))
}

use super::*;

const LANE: f32 = 16.0;

const ROW: f32 = 24.0;

pub(crate) const ROW_AIR: f32 = (ROW - typography::BODY.line_height) / 2.0;

fn chevron(theme: &Theme, open: bool) -> El {
  let glyph = icon(&glyph::CHEVRON, 12.0).color(theme.palette.ink_tertiary);

  if open { glyph.rotate(FRAC_PI_2) } else { glyph }
}

pub(crate) fn disclosure(
  s: &State,
  theme: &Theme,
  key: String,
  leading: Option<El>,
  label: String,
) -> El {
  let p = theme.palette;

  let open = s.expanded.contains(&key);

  let toggle = key.clone();

  row()
    .key(key)
    .h(ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .hover_group()
    .children(leading)
    .child(
      text(label)
        .font(typography::BODY)
        .color(p.ink_secondary)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    )
    .child(chevron(theme, open).group_opacity(0.6, 1.0))
    .on_press(move |s: &mut State| s.toggle(&toggle))
}

fn eyes(theme: &Theme, blinking: bool) -> El {
  let dot = || {
    el()
      .size(2.5, 2.5)
      .radius(radius::FULL)
      .fill(theme.palette.ink_secondary)
  };

  let eyes = row()
    .size(LANE, LANE)
    .gap(3.0)
    .center()
    .child(dot())
    .child(dot());

  if blinking && !theme.reduced_motion {
    eyes.cycle(Cycle {
      fps: Cycle::DISPLAY_RATE,
      period: 2.0,
      phase: 0.0,
      still: 1.0,
      stops: &[(0.0, 1.0), (0.9, 1.0), (0.95, 0.1), (1.0, 1.0)],
    })
  } else {
    eyes
  }
}

fn lane(glyph: &'static Icon, color: Color) -> El {
  el()
    .size(LANE, LANE)
    .center()
    .child(icon(glyph, 14.0).color(color))
}

pub(crate) fn rail(theme: &Theme, child: El) -> El {
  row()
    .w_full()
    .child(
      el()
        .w(1.0)
        .ml(7.0)
        .mr(14.0)
        .self_stretch()
        .fill(theme.palette.line),
    )
    .child(col().grow(1.0).shrink().min_w(0.0).child(child))
}

pub(crate) fn step(s: &State, theme: &Theme, run: RunId, step: &Step) -> El {
  let p = theme.palette;

  match step {
    Step::Summary { activity, tools } => {
      let key = format!("run-{run}/summary-{}", tools[0].0);

      let open = s.expanded.contains(&key);

      let mut group = col().w_full().child(disclosure(
        s,
        theme,
        key,
        Some(lane(activity.icon(), p.ink_tertiary)),
        activity.label(),
      ));

      if open {
        group = group.child(rail(
          theme,
          col()
            .w_full()
            .gap(space::SPACE_1)
            .children(tools.iter().map(|(index, kind, title)| {
              tool(
                theme,
                run,
                *index,
                *kind,
                ToolCallStatus::Completed,
                title,
                false,
              )
            })),
        ));
      }

      group
    }
    Step::Thought { index, live, text } => {
      thought(s, theme, run, *index, *live, text)
    }
    Step::Tool {
      change,
      index,
      kind,
      live,
      status,
      title,
    } => {
      let header = tool(theme, run, *index, *kind, *status, title, *live);

      let Some(change) = change else {
        return header;
      };

      let key = format!("run-{run}/change-{index}");

      let open = s.expanded.contains(&key);

      let toggle = key.clone();

      let mut group = col().w_full().child(
        header
          .key(key.clone())
          .hover_group()
          .child(
            row()
              .gap(space::SPACE_1)
              .child(
                text(format!("+{}", change.added))
                  .font(typography::CAPTION)
                  .color(p.diff_add),
              )
              .child(
                text(format!("−{}", change.removed))
                  .font(typography::CAPTION)
                  .color(p.diff_del),
              ),
          )
          .child(chevron(theme, open).group_opacity(0.6, 1.0))
          .on_press(move |s: &mut State| s.toggle(&toggle)),
      );

      if open {
        group = group.child(rail(
          theme,
          transcript::answer(theme, key, &change.markdown, false)
            .py(space::SPACE_1),
        ));
      }

      group
    }
  }
}

pub(crate) fn steps(
  s: &State,
  theme: &Theme,
  run: RunId,
  steps: &[Step],
) -> El {
  col()
    .w_full()
    .gap(space::SPACE_1)
    .children(steps.iter().map(|item| step(s, theme, run, item)))
}

fn thought(
  s: &State,
  theme: &Theme,
  run: RunId,
  index: usize,
  live: bool,
  content: &str,
) -> El {
  let p = theme.palette;

  let key = format!("run-{run}/thought-{index}");

  if live {
    let tail = content
      .char_indices()
      .rev()
      .nth(280)
      .map_or(content, |(start, _)| &content[start..]);

    return col()
      .key(key)
      .w_full()
      .child(
        row()
          .h(ROW)
          .gap(space::SPACE_1_5)
          .center_y()
          .child(eyes(theme, true))
          .child(shimmer::shimmer(
            theme,
            "thinking",
            "Thinking",
            typography::BODY,
          )),
      )
      .child(
        text(tail.trim().to_owned())
          .font(typography::BODY)
          .color(p.ink_tertiary)
          .wrap()
          .max_lines(3)
          .pl(22.0)
          .w_full(),
      );
  }

  let open = s.expanded.contains(&key);

  let mut group = col().w_full().child(disclosure(
    s,
    theme,
    key,
    Some(eyes(theme, false)),
    "Thought".into(),
  ));

  if open {
    group = group.child(rail(
      theme,
      text(content.trim().to_owned())
        .font(typography::BODY)
        .color(p.ink_secondary)
        .wrap()
        .w_full()
        .selectable(true)
        .py(space::SPACE_1),
    ));
  }

  group
}

fn tool(
  theme: &Theme,
  run: RunId,
  index: usize,
  kind: WorkKind,
  status: ToolCallStatus,
  title: &str,
  live: bool,
) -> El {
  let p = theme.palette;

  let glyph = if status == ToolCallStatus::Failed {
    lane(&glyph::CROSS, p.danger)
  } else {
    lane(kind.icon(), p.ink_tertiary)
  };

  let label = if live {
    shimmer::shimmer(theme, "shimmer", title, typography::BODY)
  } else {
    text(title.to_owned())
      .font(typography::BODY)
      .color(if status == ToolCallStatus::Pending {
        p.ink_tertiary
      } else {
        p.ink_secondary
      })
      .truncate_middle()
  };

  let help = if status == ToolCallStatus::Failed {
    format!("Failed: {title}")
  } else {
    title.to_owned()
  };

  row()
    .key(format!("run-{run}/tool-{index}"))
    .w_full()
    .h(ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .help(help)
    .child(glyph)
    .child(label.shrink().min_w(0.0))
}

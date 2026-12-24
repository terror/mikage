use super::*;

const LANE: f32 = 16.0;

const LINES: usize = 12;

pub(crate) const ROW: f32 = 24.0;

const WELL: f32 = 280.0;

fn call(s: &State, theme: &Theme, run: RunId, call: &Call, now: i64) -> El {
  let p = theme.palette;

  let header = tool(theme, run, call);

  let (key, trailing) = match Change::new(&call.detail.content) {
    Some(change) => (
      format!("run-{run}/change-{}", call.index),
      Some((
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
        change,
      )),
    ),
    None if Detail::shown(call.detail) => {
      (format!("run-{run}/tool-{}", call.index), None)
    }
    None => return header,
  };

  let open = s.expanded.contains(&key);

  let toggle = key.clone();

  let (counts, change) = trailing.unzip();

  let diff = change.is_some();

  let body = if open {
    Some(rail(
      theme,
      match change {
        Some(change) => {
          col().w_full().children(files(s, theme, run, call)).child(
            transcript::answer(
              s,
              theme,
              key.clone(),
              &change.markdown,
              false,
              now,
            )
            .py(Block::INSET),
          )
        }
        None => detail(s, theme, &key, call),
      },
    ))
  } else {
    None
  };

  col()
    .w_full()
    .child(
      header
        .key(key)
        .focusable(true)
        .keyboard_focus_only()
        .press_on_return()
        .expanded(open)
        .hover_group()
        .children(counts)
        .children(diff.then(|| {
          let index = call.index;

          icon_button::icon_button(
            theme,
            format!("run-{run}/change-{index}/open"),
            &glyph::MAXIMIZE,
            20.0,
            "Open diff",
          )
          .radius(radius::SM)
          .group_opacity(0.0, 1.0)
          .on_press(move |s: &mut State| {
            s.open_diff(Scope::Tool { index, run }, None);
          })
        }))
        .child(
          chevron(theme, open).group_opacity(if open { 1.0 } else { 0.0 }, 1.0),
        )
        .on_press(move |s: &mut State| s.toggle(&toggle)),
    )
    .children(body)
}

fn chevron(theme: &Theme, open: bool) -> El {
  let glyph = icon(&glyph::CHEVRON, 12.0).color(theme.palette.ink_tertiary);

  if open { glyph.rotate(FRAC_PI_2) } else { glyph }
}

pub(crate) fn compaction(
  theme: &Theme,
  key: String,
  state: &CompactionState,
) -> El {
  let p = theme.palette;

  let (title, detail) = match state {
    CompactionState::Completed { reduction } => (
      "Context compacted",
      reduction.map(|Reduction { after, before }| {
        format!(
          "{} → {} tokens",
          usage::compact(before),
          usage::compact(after),
        )
      }),
    ),
    CompactionState::Failed { message } => (
      "Context compaction failed",
      message.as_deref().map(line::flatten),
    ),
    CompactionState::Running if theme.reduced_motion => {
      ("Compacting context", None)
    }
    CompactionState::Running => ("Compacting context…", None),
    CompactionState::Stopped => ("Context compaction stopped", None),
  };

  let glyph = if matches!(state, CompactionState::Failed { .. }) {
    lane(&glyph::CROSS, p.danger)
  } else {
    lane(&glyph::MINIMIZE, p.ink_tertiary)
  };

  status(
    theme,
    key,
    glyph,
    title,
    detail,
    *state == CompactionState::Running,
  )
}

fn detail(s: &State, theme: &Theme, key: &str, call: &Call) -> El {
  let p = theme.palette;

  let done = matches!(
    call.status,
    ToolCallStatus::Completed | ToolCallStatus::Failed
  );

  let well = well(theme, format!("{key}/detail"));

  match Detail::new(call.kind, call.status, call.title, call.detail) {
    Detail::Command {
      command,
      exit,
      output: result,
    } => well
      .child(
        row()
          .w_full()
          .gap(space::SPACE_1_5)
          .child(text("$").font(typography::MONO).color(p.ink_tertiary))
          .child(
            text(command.clone())
              .font(typography::MONO)
              .color(p.ink)
              .wrap()
              .selectable(true)
              .text_highlights(s.marks(
                theme,
                &format!("{key}/command"),
                &command,
                &(0..command.len()),
              ))
              .grow(1.0)
              .shrink()
              .min_w(0.0),
          )
          .children(exit.map(|exit| {
            text(format!("exit {exit}"))
              .font(typography::MONO_SM)
              .color(p.danger)
          })),
      )
      .children(output(s, theme, key, &result, true, done)),
    Detail::Input {
      input,
      output: result,
    } => {
      let marks =
        s.marks(theme, &format!("{key}/input"), &input, &(0..input.len()));

      let input = text(input)
        .font(typography::MONO_SM)
        .color(p.ink_secondary)
        .wrap()
        .selectable(true)
        .w_full();

      well
        .child(if marks.is_empty() {
          input.max_lines(8)
        } else {
          input.text_highlights(marks)
        })
        .children(output(s, theme, key, &result, false, false))
    }
    Detail::Output { output: result } => {
      well.children(output(s, theme, key, &result, false, done))
    }
    Detail::Target {
      output: result,
      target,
    } => well
      .child(
        text(target.clone())
          .font(typography::MONO)
          .color(p.ink)
          .truncate_middle()
          .text_highlights(s.marks(
            theme,
            &format!("{key}/target"),
            &target,
            &(0..target.len()),
          ))
          .help(target)
          .w_full(),
      )
      .children(output(s, theme, key, &result, false, false)),
  }
}

pub(crate) fn disclosure(
  s: &State,
  theme: &Theme,
  key: String,
  leading: Option<El>,
  label: &str,
) -> El {
  heading(s, theme, key, leading, self::label(theme, label))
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

fn files(s: &State, theme: &Theme, run: RunId, call: &Call) -> Option<El> {
  let p = theme.palette;

  let worktree = s
    .model
    .runs()
    .get(&run)
    .and_then(|run| s.model.threads().get(&run.thread))
    .map_or_default(|thread| thread.worktree.clone());

  let files = Change::files(&call.detail.content, &worktree);

  (files.len() > 1).then(|| {
    col()
      .key(format!("run-{run}/change-{}/files", call.index))
      .w_full()
      .pt(Block::INSET)
      .children(files.into_iter().map(|file| {
        row()
          .w_full()
          .h(ROW)
          .gap(space::SPACE_1)
          .center_y()
          .child(
            text(file.path)
              .font(typography::CAPTION)
              .color(p.ink_secondary)
              .truncate_middle()
              .shrink()
              .min_w(0.0),
          )
          .child(
            text(format!("+{}", file.additions))
              .font(typography::CAPTION)
              .color(p.diff_add),
          )
          .child(
            text(format!("−{}", file.deletions))
              .font(typography::CAPTION)
              .color(p.diff_del),
          )
      }))
  })
}

pub(crate) fn group(
  s: &State,
  theme: &Theme,
  run: RunId,
  first: usize,
  steps: &[Step],
  now: i64,
) -> El {
  let p = theme.palette;

  if !Step::works(steps) {
    return self::steps(s, theme, run, steps, now);
  }

  let steps = Step::flatten(steps.to_vec());

  let tally = Tally::new(
    &steps
      .iter()
      .filter_map(|step| match step {
        Step::Tool(call) => Some(call),
        Step::Receipt(_) | Step::Summary { .. } | Step::Thought { .. } => None,
      })
      .collect::<Vec<&Call>>(),
  );

  let key = format!("run-{run}/group-{first}");

  let open = s.expanded.contains(&key);

  let data = s.model.runs().get(&run);

  let stamp = data
    .and_then(|run| run.started)
    .map(|started| Stamp::new(started.into(), now));

  let summary = data.and_then(|run| run.summaries.get(&first));

  let title = match summary {
    Some(summary) => label(theme, summary)
      .key(format!("{key}/summary"))
      .help(tally.to_string()),
    None => label(theme, &tally.to_string()).key(format!("{key}/tally")),
  };

  col()
    .w_full()
    .child(
      heading(
        s,
        theme,
        key,
        Some(lane(tally.icon(), p.ink_tertiary)),
        title,
      )
      .w_full()
      .child(el().grow(1.0))
      .children(stamp.map(|stamp| {
        text(stamp.to_string())
          .key("stamp")
          .font(typography::CAPTION)
          .color(p.ink_tertiary)
          .help(stamp.long())
      })),
    )
    .children(
      open.then(|| rail(theme, self::steps(s, theme, run, &steps, now))),
    )
}

fn heading(
  s: &State,
  theme: &Theme,
  key: String,
  leading: Option<El>,
  label: El,
) -> El {
  let open = s.expanded.contains(&key);

  let toggle = key.clone();

  row()
    .key(key)
    .h(ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .clip_y()
    .hover_group()
    .children(leading)
    .child(label)
    .child(chevron(theme, open).group_opacity(0.6, 1.0))
    .focusable(true)
    .keyboard_focus_only()
    .press_on_return()
    .expanded(open)
    .on_press(move |s: &mut State| s.toggle(&toggle))
}

fn label(theme: &Theme, label: &str) -> El {
  text(line::flatten(label))
    .font(typography::BODY)
    .color(theme.palette.ink_secondary)
    .truncate_fade()
    .shrink()
    .min_w(0.0)
}

pub(crate) fn lane(glyph: &'static Icon, color: Color) -> El {
  el()
    .size(LANE, LANE)
    .center()
    .child(icon(glyph, 14.0).color(color))
}

pub(crate) fn notice(theme: &Theme, key: String, label: &str) -> El {
  let p = theme.palette;

  row()
    .key(key)
    .w_full()
    .h(ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .help(label.to_owned())
    .child(lane(&glyph::TERMINAL, p.ink_tertiary))
    .child(
      text(line::flatten(label))
        .font(typography::BODY)
        .color(p.ink_secondary)
        .truncate_middle()
        .shrink()
        .min_w(0.0),
    )
}

fn output(
  s: &State,
  theme: &Theme,
  key: &str,
  output: &str,
  tail: bool,
  empty: bool,
) -> Vec<El> {
  let p = theme.palette;

  if output.is_empty() {
    return if empty {
      vec![
        text("No output.")
          .font(typography::MONO_SM)
          .color(p.ink_tertiary),
      ]
    } else {
      Vec::new()
    };
  }

  let all = format!("{key}/all");

  let window = window(output, tail);

  let shown = window
    .clone()
    .filter(|_| !s.expanded.contains(&all))
    .unwrap_or(0..output.len());

  let body = col()
    .w_full()
    .max_h(WELL)
    .child(
      text(output[shown.clone()].to_owned())
        .font(typography::MONO_SM)
        .color(p.ink_secondary)
        .wrap()
        .selectable(true)
        .text_highlights(s.marks(
          theme,
          &format!("{key}/output"),
          output,
          &shown,
        ))
        .w_full(),
    )
    .scroll(if tail {
      ScrollSpec::stick_bottom()
    } else {
      ScrollSpec::default()
    });

  if window.is_none() {
    return vec![body];
  }

  let label = if s.expanded.contains(&all) {
    "Show less".to_owned()
  } else {
    format!("Show all {} lines", output.lines().count())
  };

  let toggle = all.clone();

  vec![
    body,
    row().child(
      Button::new(all, &label)
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Quiet)
        .build(theme)
        .on_press(move |s: &mut State| s.toggle(&toggle)),
    ),
  ]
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

fn receipt(s: &State, theme: &Theme, receipt: &Receipt) -> El {
  let p = theme.palette;

  let Receipt {
    answer,
    key,
    label,
    prompt,
    ..
  } = receipt;

  let label = row()
    .gap(space::SPACE_2)
    .shrink()
    .min_w(0.0)
    .child(self::label(theme, label))
    .children(
      answer
        .as_ref()
        .map(|answer| self::label(theme, answer).color(p.ink)),
    );

  let header = heading(
    s,
    theme,
    key.clone(),
    Some(lane(&glyph::MESSAGE, p.ink_tertiary)),
    label,
  )
  .matched(key.clone())
  .matched_crop()
  .w_full();

  let body = s.expanded.contains(key).then(|| {
    let site = format!("{key}/prompt");

    rail(
      theme,
      well(theme, site.clone()).child(
        text(prompt.clone())
          .font(typography::MONO)
          .color(p.ink)
          .wrap()
          .selectable(true)
          .text_highlights(s.marks(theme, &site, prompt, &(0..prompt.len())))
          .w_full(),
      ),
    )
  });

  col().w_full().child(header).children(body)
}

pub(crate) fn retry(theme: &Theme, key: String, retry: &Retry) -> El {
  let p = theme.palette;

  let progress = match retry.limit {
    Some(limit) => format!("{}/{limit}", retry.attempt),
    None => retry.attempt.to_string(),
  };

  let retries = if retry.attempt == 1 {
    "retry"
  } else {
    "retries"
  };

  let title = match retry.state {
    RetryState::Failed => {
      format!("Provider error after {progress} {retries}")
    }
    RetryState::Recovered => {
      format!("Provider recovered ({progress} {retries})")
    }
    RetryState::Retrying { .. } => format!("Retrying provider ({progress})"),
    RetryState::Stopped => format!("Provider retry stopped ({progress})"),
  };

  let reason = line::flatten(&retry.reason);

  let detail = match retry.state {
    RetryState::Retrying { wait: Some(wait) } => {
      let wait = if wait < 1000 {
        format!("{wait}ms")
      } else {
        let tenths = (wait + 50) / 100;

        if tenths % 10 == 0 {
          format!("{}s", tenths / 10)
        } else {
          format!("{}.{}s", tenths / 10, tenths % 10)
        }
      };

      let reason = reason.trim_end_matches('.');

      if reason.is_empty() {
        format!("Retrying in {wait}.")
      } else {
        format!("{reason}. Retrying in {wait}.")
      }
    }
    RetryState::Failed
    | RetryState::Recovered
    | RetryState::Retrying { wait: None }
    | RetryState::Stopped => reason,
  };

  let glyph = if retry.state == RetryState::Failed {
    lane(&glyph::CROSS, p.danger)
  } else {
    lane(&glyph::REFRESH, p.ink_tertiary)
  };

  status(
    theme,
    key,
    glyph,
    &title,
    Some(detail).filter(|detail| !detail.is_empty()),
    retry.retrying(),
  )
}

pub(crate) fn sites(
  run: RunId,
  step: &Step,
  opens: &[String],
  sites: &mut Vec<Site>,
) {
  let within = |key: String| [opens, &[key]].concat();

  match step {
    Step::Receipt(Receipt { key, prompt, .. }) => sites.push(Site::text(
      format!("{key}/prompt"),
      prompt,
      within(key.clone()),
    )),
    Step::Summary { calls, .. } => {
      let opens = within(format!("run-{run}/summary-{}", calls[0].index));

      for call in calls {
        targets(run, call, &opens, sites);
      }
    }
    Step::Thought {
      index,
      live: false,
      text,
    } => {
      let key = format!("run-{run}/thought-{index}");

      sites.push(Site::text(key.clone(), text.trim(), within(key)));
    }
    Step::Thought { live: true, .. } => {}
    Step::Tool(call) => targets(run, call, opens, sites),
  }
}

fn stack(rows: impl Iterator<Item = El>) -> El {
  col()
    .w_full()
    .growth(GrowthSpec::default())
    .children(rows.map(|row| row.fold_glide(motion::SETTLE)))
}

fn status(
  theme: &Theme,
  key: String,
  glyph: El,
  title: &str,
  detail: Option<String>,
  live: bool,
) -> El {
  let p = theme.palette;

  let label = if live {
    shimmer::shimmer(theme, "shimmer", title, typography::BODY)
  } else {
    text(title.to_owned())
      .font(typography::BODY)
      .color(p.ink_secondary)
      .nowrap()
  };

  let help = match &detail {
    Some(detail) => format!("{title}. {detail}"),
    None => title.to_owned(),
  };

  row()
    .key(key)
    .w_full()
    .h(ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .clip_y()
    .help(help)
    .child(glyph)
    .child(
      row()
        .gap(space::SPACE_2)
        .shrink()
        .min_w(0.0)
        .child(label)
        .children(detail.map(|detail| {
          text(detail)
            .font(typography::BODY)
            .color(p.ink_tertiary)
            .truncate_fade()
            .shrink()
            .min_w(0.0)
        })),
    )
}

pub(crate) fn step(
  s: &State,
  theme: &Theme,
  run: RunId,
  step: &Step,
  now: i64,
) -> El {
  let p = theme.palette;

  match step {
    Step::Receipt(receipt) => self::receipt(s, theme, receipt),
    Step::Summary { activity, calls } => {
      let key = format!("run-{run}/summary-{}", calls[0].index);

      let open = s.expanded.contains(&key);

      let mut group = col().w_full().child(disclosure(
        s,
        theme,
        key,
        Some(lane(activity.icon(), p.ink_tertiary)),
        &activity.label(),
      ));

      if open {
        group = group.child(rail(
          theme,
          stack(calls.iter().map(|item| call(s, theme, run, item, now))),
        ));
      }

      group
    }
    Step::Thought { index, live, text } => {
      thought(s, theme, run, *index, *live, text)
    }
    Step::Tool(item) => call(s, theme, run, item, now),
  }
}

pub(crate) fn steps(
  s: &State,
  theme: &Theme,
  run: RunId,
  steps: &[Step],
  now: i64,
) -> El {
  stack(steps.iter().map(|item| step(s, theme, run, item, now)))
}

fn targets(run: RunId, call: &Call, opens: &[String], sites: &mut Vec<Site>) {
  if let Some(change) = Change::new(&call.detail.content) {
    let key = format!("run-{run}/change-{}", call.index);

    sites.push(Site::markdown(
      key.clone(),
      &change.markdown,
      [opens, &[key]].concat(),
    ));

    return;
  }

  if !Detail::shown(call.detail) {
    return;
  }

  let key = format!("run-{run}/tool-{}", call.index);

  let opens = [opens, std::slice::from_ref(&key)].concat();

  let site = |name: &str, text: &str| {
    Site::text(format!("{key}/{name}"), text, opens.clone())
  };

  let (shown, output, tail) =
    match Detail::new(call.kind, call.status, call.title, call.detail) {
      Detail::Command {
        command, output, ..
      } => (Some(site("command", &command)), output, true),
      Detail::Input { input, output } => {
        (Some(site("input", &input)), output, false)
      }
      Detail::Output { output } => (None, output, false),
      Detail::Target { output, target } => {
        (Some(site("target", &target)), output, false)
      }
    };

  sites.extend(shown);

  sites.push(Site {
    window: window(&output, tail).map(|window| (window, format!("{key}/all"))),
    ..site("output", &output)
  });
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
    key.clone(),
    Some(eyes(theme, false)),
    "Thought",
  ));

  if open {
    let content = content.trim();

    group = group.child(rail(
      theme,
      text(content.to_owned())
        .font(typography::BODY)
        .color(p.ink_secondary)
        .wrap()
        .w_full()
        .selectable(true)
        .text_highlights(s.marks(theme, &key, content, &(0..content.len())))
        .py(Block::INSET),
    ));
  }

  group
}

fn tool(theme: &Theme, run: RunId, call: &Call) -> El {
  let p = theme.palette;

  let glyph = if call.status == ToolCallStatus::Failed {
    lane(&glyph::CROSS, p.danger)
  } else {
    lane(call.kind.icon(), p.ink_tertiary)
  };

  let label = if call.live {
    shimmer::shimmer(theme, "shimmer", call.title, typography::BODY)
  } else {
    text(line::flatten(call.title))
      .font(typography::BODY)
      .color(if call.status == ToolCallStatus::Pending {
        p.ink_tertiary
      } else {
        p.ink_secondary
      })
      .truncate_middle()
  };

  let help = if call.status == ToolCallStatus::Failed {
    format!("Failed: {}", call.title)
  } else {
    call.title.to_owned()
  };

  row()
    .key(format!("run-{run}/tool-{}", call.index))
    .matched(format!("run-{run}/tool-{}", call.index))
    .matched_crop()
    .w_full()
    .h(ROW)
    .gap(space::SPACE_1_5)
    .center_y()
    .clip_y()
    .help(help)
    .child(glyph)
    .child(label.shrink().min_w(0.0))
}

fn well(theme: &Theme, key: String) -> El {
  let p = theme.palette;

  col()
    .key(key)
    .w_full()
    .my(Block::INSET)
    .px(space::SPACE_3)
    .py(space::SPACE_2_5)
    .gap(space::SPACE_2)
    .radius(radius::MD)
    .fill(p.surface_recessed)
    .box_shadow(shadow::well(p.line))
}

pub(crate) fn window(output: &str, tail: bool) -> Option<Range<usize>> {
  let mut lines = Vec::new();

  let mut start = 0;

  for line in output.split_inclusive('\n') {
    let content = line
      .strip_suffix('\n')
      .map_or(line, |line| line.strip_suffix('\r').unwrap_or(line));

    lines.push(start..start + content.len());

    start += line.len();
  }

  if lines.len() <= LINES {
    return None;
  }

  let (first, last) = if tail {
    (lines.len() - LINES, lines.len() - 1)
  } else {
    (0, LINES - 1)
  };

  Some(lines[first].start..lines[last].end)
}

#[cfg(test)]
mod tests {
  #[test]
  fn window() {
    #[track_caller]
    fn case(output: &str, tail: bool, expected: Option<&str>) {
      assert_eq!(
        super::window(output, tail).map(|window| &output[window]),
        expected,
      );
    }

    let lines = (1..=13).map(|n| n.to_string()).collect::<Vec<String>>();

    case(&lines[..12].join("\n"), true, None);
    case(&lines.join("\n"), false, Some(&lines[..12].join("\n")));
    case(&lines.join("\r\n"), true, Some(&lines[1..].join("\r\n")));
  }
}

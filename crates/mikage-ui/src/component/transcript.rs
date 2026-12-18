use super::*;

pub(crate) fn answer(
  theme: &Theme,
  key: String,
  source: &str,
  streaming: bool,
) -> El {
  let p = theme.palette;

  let style = MarkdownStyle::from_kit(theme.kit)
    .text(p.ink)
    .muted(p.ink_secondary)
    .body_font(typography::BODY)
    .heading_font(1, typography::TITLE)
    .heading_font(2, typography::HEADING)
    .heading_font(3, typography::HEADING)
    .heading_margin(1, space::SPACE_5, space::SPACE_2)
    .heading_margin(2, space::SPACE_5, space::SPACE_2)
    .heading_margin(3, space::SPACE_5, space::SPACE_2)
    .paragraph_margin(0.0, space::SPACE_3)
    .list(space::SPACE_5, space::SPACE_1)
    .quote(p.line_strong, 2.0, space::SPACE_3, p.ink_secondary)
    .link(p.ink)
    .link_underline(p.ink_tertiary)
    .inline_code_bg(p.fill_hover)
    .inline_code_font(0.88, 400.0)
    .code_block(p.surface_recessed, p.line)
    .code_block_font(typography::MONO)
    .code_block_padding(14.0, space::SPACE_3)
    .code_block_radius(radius::LG)
    .syntax_theme(syntax::get(theme.dark))
    .diff(p.diff_add_wash, p.diff_del_wash)
    .diff_text(p.ink, p.ink_tertiary)
    .selection(p.selection);

  Markdown::new(source)
    .key(key)
    .style(style)
    .streaming(streaming)
    .reveal(if theme.reduced_motion {
      0.0
    } else {
      motion::WORD_FADE
    })
    .selectable(true)
    .copy_source(true)
    .build(theme.kit)
    .w_full()
}

fn bubble(theme: &Theme, prompt: &str) -> El {
  let p = theme.palette;

  row().w_full().justify_end().child(
    el()
      .max_w_frac(0.8)
      .min_w(40.0)
      .shrink()
      .px(space::SPACE_4)
      .py(space::SPACE_2_5)
      .radius(radius::XXL)
      .fill(p.surface_soft)
      .child(
        text(prompt.to_owned())
          .font(typography::BODY)
          .color(p.ink)
          .wrap()
          .w_full()
          .selectable(true),
      ),
  )
}

fn failed(
  theme: &Theme,
  run: RunId,
  message: &str,
  elapsed: Option<Elapsed>,
) -> El {
  let p = theme.palette;

  let title = elapsed.map_or_else(
    || "Failed".to_owned(),
    |elapsed| format!("Failed after {}", elapsed.clock()),
  );

  col()
    .key(format!("run-{run}/failed"))
    .w_full()
    .mt(space::SPACE_2)
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_2_5)
    .radius(radius::LG)
    .fill(p.danger_wash)
    .child(
      row()
        .gap(space::SPACE_1_5)
        .center_y()
        .child(icon(&glyph::CROSS, 14.0).color(p.danger))
        .child(text(title).font(typography::UI_STRONG).color(p.danger)),
    )
    .child(
      text(message.to_owned())
        .font(typography::MONO)
        .color(p.ink_secondary)
        .wrap()
        .selectable(true)
        .w_full()
        .max_h(160.0)
        .px(space::SPACE_2_5)
        .py(space::SPACE_2)
        .radius(radius::MD)
        .fill(p.surface_recessed)
        .box_shadow(shadow::well(p.line)),
    )
    .child(
      row()
        .gap(space::SPACE_2)
        .child(
          Button::new(format!("run-{run}/retry"), "Retry")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .keys(&["⌘", "R"])
            .build(theme)
            .on_press(move |s: &mut State| s.retry(run)),
        )
        .child({
          let message = message.to_owned();

          Button::new(format!("run-{run}/copy"), "Copy error")
            .size(ButtonSize::Sm)
            .build(theme)
            .on_press(move |_: &mut State, tx: &mut Tx| {
              tx.copy(message.clone());
            })
        }),
    )
}

fn footer(
  s: &State,
  theme: &Theme,
  run: &Run,
  steps: usize,
  elapsed: Option<Elapsed>,
) -> El {
  let p = theme.palette;

  let mut parts = Vec::new();

  if let Some(session) = run
    .session
    .and_then(|session| s.model.sessions().get(&session))
  {
    parts.push(session.harness.to_string());
  }

  if let Some(elapsed) = elapsed {
    parts.push(elapsed.prose());
  }

  if steps > 0 {
    parts.push(Count::new(steps, "step", "steps").to_string());
  }

  if let RunState::Completed { stop_reason } = run.state {
    let reason = match stop_reason {
      StopReason::Cancelled => Some("Stopped"),
      StopReason::EndTurn => None,
      StopReason::MaxTokens => Some("Hit the token limit"),
      StopReason::MaxTurnRequests => Some("Hit the turn limit"),
      StopReason::Other => Some("Ended"),
      StopReason::Refusal => Some("The model declined"),
    };

    parts.extend(reason.map(str::to_owned));
  }

  row().h(22.0).mt(space::SPACE_2).center_y().child(
    text(parts.join(" · "))
      .font(typography::CAPTION)
      .color(p.ink_tertiary),
  )
}

fn marker(theme: &Theme, approval: &Approval) -> El {
  row()
    .key("marker")
    .h(28.0)
    .gap(space::SPACE_1_5)
    .center_y()
    .child(
      el()
        .size(16.0, 16.0)
        .center()
        .child(status_glyph::status_glyph(theme, Status::NeedsYou)),
    )
    .child(
      text(format!("Waiting for you · {}", approval.title))
        .font(typography::UI)
        .color(theme.palette.ink_secondary)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    )
}

fn note(theme: &Theme, label: &str) -> El {
  row().h(22.0).mt(space::SPACE_2).center_y().child(
    text(label.to_owned())
      .font(typography::CAPTION)
      .color(theme.palette.ink_tertiary),
  )
}

fn run(s: &State, theme: &Theme, id: RunId, run: &Run, now: i64) -> El {
  let p = theme.palette;

  let running = run.state == RunState::Running;

  let transcript = if running {
    s.streams.get(&id).unwrap_or(&run.transcript)
  } else {
    &run.transcript
  };

  let items = transcript.items();

  let elapsed = s.timings.get(&id).map(|timing| timing.elapsed(now));

  let work = items
    .iter()
    .filter(|item| !matches!(item, Item::Message { .. } | Item::Plan { .. }))
    .count();

  let folds = matches!(
    run.state,
    RunState::Completed { stop_reason } if stop_reason != StopReason::Cancelled
  ) && work > 0;

  let row_first = folds
    || !matches!(
      items.first(),
      Some(Item::Message { .. } | Item::Plan { .. })
    );

  let mut body = col()
    .w_full()
    .pt(if row_first {
      space::SPACE_8 - work::ROW_AIR
    } else {
      space::SPACE_8
    })
    .motion(motion::SETTLE);

  if folds {
    let indexed = items.iter().enumerate().collect::<Vec<_>>();

    let steps = Step::plan(&indexed, None);

    let key = format!("run-{id}/fold");

    let open = s.expanded.contains(&key);

    let label = match elapsed {
      Some(elapsed) => format!(
        "Worked for {} · {}",
        elapsed.prose(),
        Count::new(work, "step", "steps")
      ),
      None => format!("Worked · {}", Count::new(work, "step", "steps")),
    };

    body = body.child(work::disclosure(s, theme, key, None, label));

    if open {
      body = body.child(work::steps(s, theme, id, &steps));
    }

    body = body.child(
      hairline(p.line)
        .key(format!("run-{id}/rule"))
        .mt(space::SPACE_1),
    );

    let kept = steps.into_iter().filter(Step::kept).collect::<Vec<Step>>();

    let shown = !open && !kept.is_empty();

    if shown {
      body = body.child(
        work::steps(s, theme, id, &kept)
          .key(format!("run-{id}/kept"))
          .mt(space::SPACE_2),
      );
    }

    let mut answers = col()
      .key(format!("run-{id}/answers"))
      .w_full()
      .pt(if shown {
        space::SPACE_5 - work::ROW_AIR
      } else {
        space::SPACE_5
      })
      .gap(space::SPACE_3);

    for (index, item) in items.iter().enumerate() {
      match item {
        Item::Message { text } => {
          answers = answers.child(answer(
            theme,
            format!("run-{id}/message-{index}"),
            text,
            false,
          ));
        }
        Item::Plan { entries } => {
          answers = answers.child(plan::plan(
            theme,
            format!("run-{id}/plan-{index}"),
            entries,
          ));
        }
        Item::Thought { .. } | Item::ToolCall { .. } => {}
      }
    }

    body = body.child(answers);
  } else {
    let live = Step::live(items, running);

    let mut group = Vec::new();

    let mut first = true;

    let mut gap = || {
      let gap = if first {
        0.0
      } else {
        space::SPACE_5 - work::ROW_AIR
      };
      first = false;
      gap
    };

    for (index, item) in items.iter().enumerate() {
      let shown = match item {
        Item::Message { text } => answer(
          theme,
          format!("run-{id}/message-{index}"),
          text,
          running && index + 1 == items.len(),
        ),
        Item::Plan { entries } => {
          plan::plan(theme, format!("run-{id}/plan-{index}"), entries)
        }
        Item::Thought { .. } | Item::ToolCall { .. } => {
          group.push((index, item));
          continue;
        }
      };

      if !group.is_empty() {
        let steps = Step::plan(&group, live);
        body = body.child(
          work::steps(s, theme, id, &steps)
            .key(format!("run-{id}/steps-{}", group[0].0))
            .mt(gap()),
        );
        group.clear();
      }

      body = body.child(shown.mt(gap()));
    }

    if !group.is_empty() {
      let steps = Step::plan(&group, live);
      body = body.child(
        work::steps(s, theme, id, &steps)
          .key(format!("run-{id}/steps-{}", group[0].0))
          .mt(gap()),
      );
    }

    if running
      && let Some((_, approval)) = s
        .pending(run.thread)
        .filter(|(_, approval)| Some(approval.session) == run.session)
    {
      body = body.child(marker(theme, approval).mt(space::SPACE_1));
    }
  }

  body = body.children(task::tasks(s, theme, id));

  match &run.state {
    RunState::Completed { .. } => {
      let footer = if folds {
        footer(s, theme, run, 0, None)
      } else {
        footer(s, theme, run, work, elapsed)
      };

      body = body.child(footer.key(format!("run-{id}/footer")));
    }
    RunState::Failed { message } => {
      body = body.child(failed(theme, id, message, elapsed));
    }
    RunState::Cancelled => {
      body = body.child(note(theme, "Cancelled").key(format!("run-{id}/note")));
    }
    RunState::Queued => {
      body = body.child(note(theme, "Queued").key(format!("run-{id}/note")));
    }
    RunState::Running => {}
  }

  let head = match run.origin {
    Origin::Agent { thread } => sent(s, theme, thread, &run.prompt),
    Origin::Task { task } => match s.model.tasks().get(&task) {
      Some(task) if task.parent == run.thread => {
        task::result(s, theme, id, task)
      }
      Some(task) => sent(s, theme, task.parent, &run.prompt),
      None => bubble(theme, &run.prompt),
    },
    Origin::User => bubble(theme, &run.prompt),
  };

  col()
    .key(format!("run-{id}"))
    .w_full()
    .child(head)
    .child(body)
}

fn sent(s: &State, theme: &Theme, from: ThreadId, prompt: &str) -> El {
  col()
    .w_full()
    .gap(space::SPACE_1_5)
    .items_end()
    .child(
      text(format!(
        "From {}",
        s.model
          .threads()
          .get(&from)
          .map_or("another thread", |thread| thread.title.as_str())
      ))
      .font(typography::CAPTION)
      .color(theme.palette.ink_tertiary),
    )
    .child(bubble(theme, prompt))
}

pub(crate) fn transcript(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  now: i64,
) -> El {
  let runs = s
    .model
    .runs()
    .iter()
    .filter(|(_, run)| run.thread == thread);

  col()
    .key("transcript")
    .w_full()
    .px(space::SPACE_6)
    .pt(space::SPACE_10)
    .pb(space::SPACE_12)
    .items_center()
    .child(
      col()
        .w_full()
        .max_w(COLUMN)
        .gap(space::SPACE_8)
        .children(runs.map(|(id, data)| run(s, theme, *id, data, now))),
    )
    .scroll(ScrollSpec::stick_bottom())
    .on_scroll_offset({
      let scrolled = s.scrolled.clone();
      move |at: ScrollPos| {
        scrolled.set(if at.offset[1] > 4.0 { 1.0 } else { 0.0 });
      }
    })
    .clip_fade_linear(0.0, 0.0, 0.0, space::SPACE_10)
    .grow(1.0)
    .shrink()
    .min_h(0.0)
}

pub(crate) const COLUMN: f32 = 720.0;

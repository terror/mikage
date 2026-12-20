use super::*;

fn action(
  theme: &Theme,
  key: String,
  glyph: &'static Icon,
  color: Color,
  help: &str,
) -> El {
  let p = theme.palette;

  el()
    .key(key)
    .size(24.0, 24.0)
    .center()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(help.to_owned())
    .help(help.to_owned())
    .child(icon(glyph, 12.0).color(color))
}

pub(crate) fn answer(
  theme: &Theme,
  key: String,
  source: &str,
  streaming: bool,
  highlights: Vec<(Vec<Range<usize>>, markdown::Highlight)>,
) -> El {
  let p = theme.palette;

  let style = MarkdownStyle::from_kit(theme.kit)
    .text(p.ink.alpha(0.9))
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
    .inline_code_bg(p.ink.alpha(0.1))
    .inline_code_font(0.85, 400.0)
    .inline_code_pad(4.0)
    .code_block(p.surface_recessed, p.line)
    .code_block_font(typography::MONO)
    .code_block_padding(14.0, space::SPACE_3)
    .code_block_radius(radius::LG)
    .syntax_theme(syntax::get(theme.dark))
    .diff(p.diff_add_wash, p.diff_del_wash)
    .diff_text(p.diff_add, p.diff_del)
    .highlight_bg(p.find_match)
    .highlight_current_bg(p.find_current)
    .highlight_current_ring(None)
    .selection(p.selection);

  let link = p.link;

  Markdown::new(source)
    .key(key)
    .style(style)
    .link_style(move |url| {
      local(url).map(|_| {
        (
          Span::new(0, 0).color(link).weight(500.0),
          LinkPaint::new().underline(link.alpha(0.4)),
        )
      })
    })
    .on_link_tx(follow)
    .highlights(highlights)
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

fn bubble(s: &State, theme: &Theme, run: RunId, prompt: &str, now: i64) -> El {
  let p = theme.palette;

  let edit = action(
    theme,
    format!("run-{run}/edit"),
    &glyph::PENCIL,
    p.ink_secondary,
    "Edit from here",
  )
  .on_press(move |s: &mut State| s.edit(run));

  let bubble = row().w_full().justify_end().child(
    el()
      .max_w_frac(0.8)
      .min_w(40.0)
      .shrink()
      .px(space::SPACE_3)
      .py(space::SPACE_3)
      .radius(radius::XL)
      .fill(p.surface_soft)
      .child(
        text(prompt.to_owned())
          .font(typography::BODY)
          .color(p.ink)
          .wrap()
          .w_full()
          .selectable(true)
          .text_highlights(s.marks(
            theme,
            &format!("run-{run}/prompt"),
            prompt,
            &(0..prompt.len()),
          )),
      ),
  );

  let attachments = s
    .model
    .runs()
    .get(&run)
    .map(|data| data.attachments.as_slice())
    .filter(|attachments| !attachments.is_empty())
    .map(|attachments| {
      row()
        .key(format!("run-{run}/attachments"))
        .max_w_frac(0.8)
        .wrap()
        .justify_end()
        .gap(space::SPACE_1_5)
        .children(attachments.iter().map(|attachment| {
          row()
            .h(28.0)
            .px(space::SPACE_2_5)
            .gap(space::SPACE_1_5)
            .center_y()
            .radius(radius::MD)
            .fill(p.surface_soft)
            .help(attachment.to_string())
            .child(icon(&glyph::FILE, 12.0).color(p.ink_tertiary))
            .child(
              text(attachment.name().to_owned())
                .font(typography::UI)
                .color(p.ink)
                .truncate_middle(),
            )
        }))
    });

  col()
    .w_full()
    .gap(space::SPACE_1)
    .items_end()
    .hover_group()
    .children(attachments)
    .child(bubble)
    .child(
      row()
        .key(format!("run-{run}/actions"))
        .h(24.0)
        .pr(space::SPACE_1)
        .gap(space::SPACE_2)
        .center_y()
        .group_opacity(0.0, 1.0)
        .children(run.unix_ms().map(|at| stamp(theme, at, now)))
        .child(row().gap(2.0).child(edit).child(copy(
          s,
          theme,
          format!("run-{run}/copy-prompt"),
          prompt,
          now,
        ))),
    )
}

fn copy(s: &State, theme: &Theme, key: String, text: &str, now: i64) -> El {
  let p = theme.palette;

  let (glyph, color, help) = if s.copied(&key, now) {
    (&glyph::CHECK, p.ink, "Copied")
  } else {
    (&glyph::COPY, p.ink_secondary, "Copy message")
  };

  let text = text.to_owned();

  action(theme, key.clone(), glyph, color, help).on_press(
    move |s: &mut State, tx: &mut Tx| {
      let now = unix_ms();
      tx.copy(text.clone());
      tx.wake_at_unix(now + State::COPIED);
      s.copied = Some((key.clone(), now));
    },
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

fn flow(
  s: &State,
  theme: &Theme,
  id: RunId,
  items: &[(usize, &Item)],
  last: Option<usize>,
  running: bool,
  now: i64,
) -> Vec<El> {
  let streaming = items.last().map(|(index, _)| *index).filter(|_| running);

  Part::split(items, Step::live(items, running))
    .into_iter()
    .enumerate()
    .map(|(n, part)| {
      let el = match part {
        Part::Message { index, text } => {
          let key = format!("run-{id}/message-{index}");

          let highlights = s.highlights(&key, text);

          let answer =
            answer(theme, key, text, streaming == Some(index), highlights);

          if Some(index) == last {
            reply(s, theme, id, answer, text, now)
          } else {
            answer
          }
        }
        Part::Plan { entries, index } => {
          plan::plan(theme, format!("run-{id}/plan-{index}"), entries)
        }
        Part::Steps { first, steps } => work::steps(s, theme, id, &steps)
          .key(format!("run-{id}/steps-{first}")),
      };

      el.mt(if n == 0 {
        0.0
      } else {
        space::SPACE_5 - work::ROW_AIR
      })
    })
    .collect()
}

fn follow(s: &mut State, url: &str, tx: &mut Tx) {
  let Some(path) = s.locate(url) else {
    tx.open_url(url).ok();
    return;
  };

  match s.editors.get(s.editor) {
    Some(editor) => editor.open(&path),
    None => {
      tx.reveal_path(&path).ok();
    }
  }
}

fn footer(theme: &Theme, id: RunId, run: &Run) -> Option<El> {
  let RunState::Completed { stop_reason } = run.state else {
    return None;
  };

  let reason = match stop_reason {
    StopReason::Cancelled => {
      return Some(
        row()
          .gap(space::SPACE_2)
          .center_y()
          .child(note(theme, "Stopped"))
          .child(
            Button::new(format!("run-{id}/retry"), "Retry")
              .size(ButtonSize::Sm)
              .variant(ButtonVariant::Quiet)
              .build(theme)
              .mt(space::SPACE_2)
              .on_press(move |s: &mut State| s.retry(id)),
          ),
      );
    }
    StopReason::EndTurn => return None,
    StopReason::MaxTokens => "Hit the token limit",
    StopReason::MaxTurnRequests => "Hit the turn limit",
    StopReason::Other => "Ended",
    StopReason::Refusal => "The model declined",
  };

  Some(note(theme, reason))
}

pub(crate) fn local(url: &str) -> Option<&str> {
  let path = url.strip_prefix("file://").unwrap_or(url);

  let path = path.split('#').next().unwrap_or_default();

  let path = match path.split_once(':') {
    Some((path, line))
      if line.split(':').all(|part| {
        !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
      }) =>
    {
      path
    }
    Some(_) => return None,
    None => path,
  };

  (!path.is_empty()).then_some(path)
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

  let layout = Layout::new(s, id, run);

  let Layout {
    folds,
    items,
    last,
    running,
  } = layout;

  let elapsed = s.timings.get(&id).map(|timing| timing.elapsed(now));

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

  let indexed = layout.indexed();

  if folds {
    let inside = layout.inside();

    let key = format!("run-{id}/fold");

    let open = s.expanded.contains(&key);

    let label = elapsed.map_or_else(
      || "Worked".to_owned(),
      |elapsed| format!("Worked for {}", elapsed.prose()),
    );

    body = body.child(work::disclosure(s, theme, key, None, label));

    if open {
      body = body.children(flow(s, theme, id, &inside, None, false, now));
    }

    body = body.child(
      hairline(p.line)
        .key(format!("run-{id}/rule"))
        .mt(space::SPACE_1),
    );

    let kept = Step::plan(&inside, None)
      .into_iter()
      .filter(Step::kept)
      .collect::<Vec<Step>>();

    let shown = !open && !kept.is_empty();

    if shown {
      body = body.child(
        work::steps(s, theme, id, &kept)
          .key(format!("run-{id}/kept"))
          .mt(space::SPACE_2),
      );
    }

    let answers = indexed.iter().filter_map(|(index, item)| match item {
      Item::Message { text } if Some(*index) == last => {
        let key = format!("run-{id}/message-{index}");

        let highlights = s.highlights(&key, text);

        Some(reply(
          s,
          theme,
          id,
          answer(theme, key, text, false, highlights),
          text,
          now,
        ))
      }
      Item::Plan { entries } => {
        Some(plan::plan(theme, format!("run-{id}/plan-{index}"), entries))
      }
      Item::Message { .. } | Item::Thought { .. } | Item::ToolCall { .. } => {
        None
      }
    });

    body = body.child(
      col()
        .key(format!("run-{id}/answers"))
        .w_full()
        .pt(if shown {
          space::SPACE_5 - work::ROW_AIR
        } else {
          space::SPACE_5
        })
        .gap(space::SPACE_3)
        .children(answers),
    );
  } else {
    body = body.children(flow(s, theme, id, &indexed, last, running, now));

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
      body = body.children(
        footer(theme, id, run)
          .map(|footer| footer.key(format!("run-{id}/footer"))),
      );
    }
    RunState::Failed { message } => {
      body = body.child(failed(theme, id, message, elapsed));
    }
    RunState::Cancelled => {
      body = body.child(note(theme, "Cancelled").key(format!("run-{id}/note")));
    }
    RunState::Queued | RunState::Running => {}
  }

  let head = match run.origin {
    Origin::Agent { thread } => {
      sent(s, theme, sender(s, thread), id, &run.prompt, now)
    }
    Origin::Automation { automation } => sent(
      s,
      theme,
      s.model
        .automations()
        .get(&automation)
        .map_or("an automation", |automation| automation.spec.title.as_str()),
      id,
      &run.prompt,
      now,
    ),
    Origin::Task { task } => match s.model.tasks().get(&task) {
      Some(task) if task.parent == run.thread => {
        task::result(s, theme, id, task)
      }
      Some(task) => {
        sent(s, theme, sender(s, task.parent), id, &run.prompt, now)
      }
      None => bubble(s, theme, id, &run.prompt, now),
    },
    Origin::User => bubble(s, theme, id, &run.prompt, now),
  };

  col()
    .key(format!("run-{id}"))
    .w_full()
    .child(head)
    .child(body)
}

fn runs(s: &State, thread: ThreadId) -> impl Iterator<Item = (&RunId, &Run)> {
  s.model.runs().iter().filter(move |(_, run)| {
    run.thread == thread && !run.rewound && run.state != RunState::Queued
  })
}

fn sender(s: &State, thread: ThreadId) -> &str {
  s.model
    .threads()
    .get(&thread)
    .map_or("another thread", |thread| thread.title.as_str())
}

fn sent(
  s: &State,
  theme: &Theme,
  from: &str,
  run: RunId,
  prompt: &str,
  now: i64,
) -> El {
  col()
    .w_full()
    .gap(space::SPACE_1_5)
    .items_end()
    .child(
      text(format!("From {from}"))
        .font(typography::CAPTION)
        .color(theme.palette.ink_tertiary),
    )
    .child(bubble(s, theme, run, prompt, now))
}

fn reply(
  s: &State,
  theme: &Theme,
  id: RunId,
  answer: El,
  text: &str,
  now: i64,
) -> El {
  let at = s
    .timings
    .get(&id)
    .and_then(|timing| timing.ended)
    .or_else(|| id.unix_ms());

  col().w_full().hover_group().child(answer).child(
    row()
      .key(format!("run-{id}/meta"))
      .h(24.0)
      .mt(space::SPACE_1_5)
      .gap(space::SPACE_2)
      .center_y()
      .group_opacity(0.0, 1.0)
      .child(
        row()
          .gap(2.0)
          .child(copy(s, theme, format!("run-{id}/copy-reply"), text, now))
          .child(
            action(
              theme,
              format!("run-{id}/reply"),
              &glyph::REPLY,
              theme.palette.ink_secondary,
              "Reply to this response",
            )
            .on_press({
              let text = text.to_owned();
              move |s: &mut State, tx: &mut Tx| {
                s.quote(&text);
                tx.focus("composer", false);
              }
            }),
          ),
      )
      .children(at.map(|at| stamp(theme, at, now))),
  )
}

fn stamp(theme: &Theme, at: i64, now: i64) -> El {
  let stamp = Stamp::new(at, now);

  text(stamp.to_string())
    .key("stamp")
    .font(typography::CAPTION)
    .color(theme.palette.ink_secondary)
    .help(stamp.long())
}

pub(crate) fn sites(s: &State, thread: ThreadId) -> Vec<Site> {
  let mut sites = Vec::new();

  for (&id, run) in runs(s, thread) {
    let task = match run.origin {
      Origin::Task { task } => s.model.tasks().get(&task),
      Origin::Agent { .. } | Origin::Automation { .. } | Origin::User => None,
    };

    if task.is_none_or(|task| task.parent != run.thread) {
      sites.push(Site::text(
        format!("run-{id}/prompt"),
        &run.prompt,
        Vec::new(),
      ));
    }

    let layout = Layout::new(s, id, run);

    let (items, opens) = if layout.folds {
      (layout.inside(), vec![format!("run-{id}/fold")])
    } else {
      (layout.indexed(), Vec::new())
    };

    for part in Part::split(&items, Step::live(&items, layout.running)) {
      match part {
        Part::Message { index, text } => sites.push(Site::markdown(
          format!("run-{id}/message-{index}"),
          text,
          opens.clone(),
        )),
        Part::Plan { .. } => {}
        Part::Steps { steps, .. } => {
          for step in &steps {
            work::sites(id, step, &opens, &mut sites);
          }
        }
      }
    }

    if layout.folds
      && let Some(index) = layout.last
      && let Some(Item::Message { text }) = layout.items.get(index)
    {
      sites.push(Site::markdown(
        format!("run-{id}/message-{index}"),
        text,
        Vec::new(),
      ));
    }
  }

  sites
}

pub(crate) fn transcript(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  now: i64,
  inset: f32,
) -> El {
  col()
    .key("transcript")
    .w_full()
    .px(space::SPACE_6)
    .pr(space::SPACE_6 + inset)
    .pt(space::SPACE_10)
    .pb(space::SPACE_12)
    .items_center()
    .child(col().w_full().max_w(COLUMN).gap(space::SPACE_8).children(
      runs(s, thread).map(|(id, data)| run(s, theme, *id, data, now)),
    ))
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

pub(crate) const COLUMN: f32 = 644.0;

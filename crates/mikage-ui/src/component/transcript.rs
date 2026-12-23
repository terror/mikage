use super::*;

pub(crate) fn answer(
  s: &State,
  theme: &Theme,
  key: String,
  source: &str,
  streaming: bool,
  now: i64,
) -> El {
  markdown(s, theme, key, source, theme.palette.ink.alpha(0.9), now)
    .streaming(streaming)
    .reveal(if theme.reduced_motion {
      0.0
    } else {
      motion::WORD_FADE
    })
    .build(theme.kit)
    .w_full()
}

fn answered_at(s: &State, run: RunId) -> Option<i64> {
  s.timings
    .get(&run)
    .and_then(|timing| timing.ended)
    .or_else(|| run.unix_ms())
}

fn boundary(theme: &Theme, run: RunId) -> El {
  let p = theme.palette;

  let line = || el().grow(1.0).h(1.0).fill(p.line);

  row()
    .key(format!("run-{run}/new-session"))
    .w_full()
    .h(work::ROW)
    .gap(space::SPACE_2)
    .center_y()
    .child(line())
    .child(icon(&glyph::ERASER, 12.0).color(p.ink_tertiary))
    .child(
      text("New session")
        .font(typography::CAPTION)
        .color(p.ink_tertiary),
    )
    .child(line())
}

fn bubble(s: &State, theme: &Theme, run: RunId, prompt: &str, now: i64) -> El {
  let p = theme.palette;

  let edit = own(s, run).then(|| {
    icon_button::tinted(
      theme,
      format!("run-{run}/edit"),
      (&glyph::PENCIL, 12.0, p.ink_secondary),
      24.0,
      "Edit from here",
    )
    .on_press(move |s: &mut State| s.edit(run))
  });

  let body = markdown(s, theme, prompt_key(run), prompt, p.ink, now)
    .build(theme.kit)
    .w_full();

  let more = format!("run-{run}/more");

  let open = s.expanded.contains(&more);

  let folded = clip(prompt).is_some();

  let body = col().key("body").w_full().child(body);

  let body = if folded && !open {
    body.max_h(CLIPPED).clip_fade_linear(0.0, 0.0, 0.0, 48.0)
  } else {
    body
  };

  let toggle = folded.then(|| {
    let label = if open {
      "Show less"
    } else {
      "Show full message"
    };

    let toggle = more.clone();

    row().key("fold").mt(space::SPACE_1).child(
      Button::new(more, label)
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Quiet)
        .build(theme)
        .on_press(move |s: &mut State, tx: &mut Tx| {
          tx.instant();

          tx.keep_on_screen(if open {
            toggle.clone()
          } else {
            format!("run-{run}")
          });

          s.toggle(&toggle);
        }),
    )
  });

  let wordless = prompt.trim().is_empty();

  let bubble = row().w_full().justify_end().child(
    col()
      .max_w_frac(0.8)
      .min_w(40.0)
      .shrink()
      .px(space::SPACE_3)
      .py(space::SPACE_3)
      .radius(radius::XL)
      .fill(p.surface_soft)
      .child(body)
      .children(toggle),
  );

  let attachments = s
    .model
    .runs()
    .get(&run)
    .map(|data| data.attachments.as_slice())
    .filter(|attachments| !attachments.is_empty())
    .map(|attachments| {
      let media = attachments
        .iter()
        .filter(|attachment| s.thumbnails.get(attachment).is_some())
        .cloned()
        .collect::<Vec<Attachment>>();

      row()
        .key(format!("run-{run}/attachments"))
        .max_w_frac(0.8)
        .flex_wrap()
        .justify_end()
        .gap(space::SPACE_1_5)
        .children(attachments.iter().enumerate().map(|(index, attachment)| {
          if let Some(image) = s.thumbnails.get(attachment) {
            let media = media.clone();

            let position = media
              .iter()
              .position(|item| item == attachment)
              .unwrap_or_default();

            return picture(theme, attachment, &image)
              .key(format!("run-{run}/attachment-{index}"))
              .cursor(Cursor::Pointer)
              .children(attachment.video().then(|| {
                play_mark::play_mark(32.0, s.thumbnails.duration(attachment))
              }))
              .on_press(move |s: &mut State| {
                s.open_viewer(media.clone(), position);
              });
          }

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

  let copy = format!("run-{run}/copy-prompt");

  col()
    .w_full()
    .gap(space::SPACE_1)
    .items_end()
    .hover_group()
    .children(attachments)
    .children((!wordless).then_some(bubble))
    .child(
      row()
        .key(format!("run-{run}/actions"))
        .h(24.0)
        .pr(space::SPACE_1)
        .gap(space::SPACE_2)
        .center_y()
        .group_opacity(0.0, 1.0)
        .children(run.unix_ms().map(|at| stamp(theme, at, now)))
        .child(row().gap(2.0).children(edit).children((!wordless).then(
          || {
            self::copy(
              theme,
              copy.clone(),
              prompt,
              s.copied(&copy, now),
              "Copy message",
            )
          },
        ))),
    )
}

pub(crate) fn clip(prompt: &str) -> Option<usize> {
  let mut lines = 0;

  let mut end = None;

  let mut start = 0;

  for line in prompt.split_inclusive('\n') {
    let chars = line.trim_end_matches(['\n', '\r']).chars().count();

    let wrapped = chars.div_ceil(LINE).max(1);

    if end.is_none() && lines + wrapped > SHOWN {
      end = line
        .char_indices()
        .nth((SHOWN - lines) * LINE)
        .map(|(offset, _)| start + offset);
    }

    lines += wrapped;

    start += line.len();
  }

  end.filter(|_| lines >= LONG)
}

fn code(
  theme: &Theme,
  key: &str,
  card: El,
  frame: &CodeFrame<'_>,
  copied: Option<&str>,
) -> El {
  let p = theme.palette;

  let key = format!("{key}/code-{}", frame.index);

  let copy = format!("{key}/copy");

  col()
    .key(key.clone())
    .w_full()
    .hover_group()
    .child(card)
    .child(
      row()
        .pin(None, Some(space::SPACE_1_5), Some(space::SPACE_1_5), None)
        .h(24.0)
        .pl(space::SPACE_2)
        .gap(space::SPACE_1)
        .center_y()
        .radius(radius::MD)
        .fill(p.surface_recessed)
        .group_opacity(0.0, 1.0)
        .children(frame.language.map(|language| {
          text(language.to_owned())
            .font(typography::MICRO)
            .color(p.ink_tertiary)
        }))
        .children(
          (!frame.open && runnable(frame.language, frame.source)).then(|| {
            let source = frame.source.to_owned();

            icon_button::tinted(
              theme,
              format!("{key}/run"),
              (&glyph::TERMINAL, 12.0, p.ink_secondary),
              24.0,
              "Run in terminal",
            )
            .on_press(move |s: &mut State, tx: &mut Tx| {
              if let Some(id) = s.run_in_terminal(&source) {
                tx.focus(format!("terminal-{id}"), false);
              }
            })
          }),
        )
        .child(self::copy(
          theme,
          copy.clone(),
          frame.source,
          copied == Some(copy.as_str()),
          "Copy code",
        )),
    )
}

fn copy(
  theme: &Theme,
  key: String,
  text: &str,
  copied: bool,
  help: &str,
) -> El {
  let p = theme.palette;

  let (glyph, color, help) = if copied {
    (&glyph::CHECK, p.ink, "Copied")
  } else {
    (&glyph::COPY, p.ink_secondary, help)
  };

  let text = text.to_owned();

  icon_button::tinted(theme, key.clone(), (glyph, 12.0, color), 24.0, help)
    .on_press(move |s: &mut State, tx: &mut Tx| {
      let now = unix_ms();
      tx.copy(text.clone());
      tx.wake_at_unix(now + State::COPIED);
      s.copied = Some((key.clone(), now));
    })
}

fn failed(
  s: &State,
  theme: &Theme,
  run: RunId,
  message: &str,
  elapsed: Option<Elapsed>,
  retry: bool,
) -> El {
  let p = theme.palette;

  let title = elapsed.map_or_else(
    || "Failed".to_owned(),
    |elapsed| format!("Failed after {}", elapsed.clock()),
  );

  col()
    .key(format!("run-{run}/failed"))
    .w_full()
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
    .child(well(theme, format!("run-{run}/error"), message.to_owned()))
    .child(
      row()
        .gap(space::SPACE_2)
        .children(retry.then(|| {
          Button::new(format!("run-{run}/retry"), "Retry")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .keys(s.keymap.keys(Action::Retry))
            .build(theme)
            .on_press(move |s: &mut State| s.retry(run))
        }))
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
  layout: Layout,
  now: i64,
) -> Vec<(Block, El)> {
  let Layout {
    folds,
    last,
    running,
    ..
  } = layout;

  let streaming = items.last().map(|(index, _)| *index).filter(|_| running);

  Part::split(
    items,
    Receipt::all(s, id),
    &layout.groups(),
    Step::live(items, running),
  )
  .into_iter()
  .map(|part| match part {
    Part::Compaction { index, state } => (
      Block::Row,
      work::compaction(theme, format!("run-{id}/compaction-{index}"), state),
    ),
    Part::Message { index, text } => {
      let answer = answer(
        s,
        theme,
        message_key(id, index),
        text,
        streaming == Some(index),
        now,
      );

      if Some(index) == last {
        (Block::Prose, reply(s, theme, id, answer, text, now))
      } else {
        (Block::Prose, answer)
      }
    }
    Part::Plan { entries, index } => (
      Block::Row,
      plan::plan(s, theme, format!("run-{id}/plan-{index}"), entries),
    ),
    Part::Retry { index, retry } => (
      Block::Row,
      work::retry(theme, format!("run-{id}/retrying-{index}"), retry),
    ),
    Part::Steps { first, steps } => (
      Block::Row,
      if folds {
        work::group(s, theme, id, first, &steps, now)
      } else {
        work::steps(s, theme, id, &steps, now)
      }
      .key(format!("run-{id}/steps-{first}"))
      .fold_glide(motion::SETTLE),
    ),
  })
  .collect()
}

fn follow(s: &mut State, url: &str, tx: &mut Tx) {
  let Some(path) = s.locate(url) else {
    tx.open_url(url).ok();
    return;
  };

  match s.editor() {
    Some(editor) => editor.open(&path),
    None => {
      tx.reveal_path(&path).ok();
    }
  }
}

fn footer(theme: &Theme, id: RunId, run: &Run) -> Option<El> {
  let p = theme.palette;

  let RunState::Completed { stop_reason } = run.state else {
    return None;
  };

  let reason = match stop_reason {
    StopReason::Cancelled => {
      return Some(
        row()
          .h(work::ROW)
          .gap(space::SPACE_2)
          .center_y()
          .child(
            el()
              .size(16.0, 16.0)
              .center()
              .child(status_glyph::status_glyph(theme, Status::Stopped)),
          )
          .child(text("Run interrupted").font(typography::UI).color(p.ink))
          .child(
            text("Stopped by user")
              .font(typography::UI)
              .color(p.ink_tertiary),
          )
          .children((run.origin != Origin::Harness).then(|| {
            Button::new(format!("run-{id}/retry"), "Retry")
              .size(ButtonSize::Sm)
              .variant(ButtonVariant::Quiet)
              .build(theme)
              .on_press(move |s: &mut State| s.retry(id))
          })),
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

pub(crate) fn cite(s: &State, theme: &Theme, cx: &Cx<State>) -> Option<El> {
  const GAP: f32 = 6.0;

  const HEIGHT: f32 = 28.0;

  const WIDTH: f32 = 64.0;

  s.cite.as_ref()?;

  let boxes = cx.selection_rects();

  let [left, top, ..] = *boxes.first()?;

  let [_, last, _, height] = *boxes.last()?;

  let above = top - HEIGHT - GAP;

  let top = if above >= header::HEIGHT {
    above
  } else {
    last + height + GAP
  };

  let p = theme.palette;

  Some(
    row()
      .key("cite")
      .absolute(left.min(cx.window_width() - WIDTH - GAP), top)
      .size(WIDTH, HEIGHT)
      .center()
      .gap(space::SPACE_1_5)
      .radius(radius::MD)
      .fill(p.surface_float)
      .elevate(&shadow::pop(theme.palette))
      .hover_fill(p.surface_raised)
      .label("Cite selection in composer")
      .keeps_text_selection()
      .child(icon(&glyph::REPLY, 12.0).color(p.ink_secondary))
      .child(text("Cite").font(typography::CAPTION).color(p.ink))
      .on_press(|s: &mut State, tx: &mut Tx| {
        if let Some(text) = s.cite.take() {
          s.quote(&text);
          tx.clear_text_selection();
          tx.focus("composer", false);
        }
      }),
  )
}

pub(crate) fn jump(theme: &Theme) -> El {
  let p = theme.palette;

  row()
    .key("jump")
    .w_full()
    .justify_center()
    .pin(Some(0.0), Some(-44.0), Some(0.0), None)
    .child(
      el()
        .key("scroll-end")
        .size(32.0, 32.0)
        .center()
        .radius(radius::FULL)
        .fill(p.surface_float)
        .elevate(&shadow::float(theme.palette))
        .hover_fill(p.surface_raised)
        .label("Scroll to end")
        .help("Scroll to end")
        .child(icon(&glyph::ARROW_DOWN, 16.0).color(p.ink_secondary))
        .on_press(|_: &mut State, tx: &mut Tx| {
          tx.scroll_to_bottom("transcript");
        }),
    )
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

fn markdown(
  s: &State,
  theme: &Theme,
  key: String,
  source: &str,
  ink: Color,
  now: i64,
) -> Markdown {
  let p = theme.palette;

  let style = MarkdownStyle::from_kit(theme.kit)
    .text(ink)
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
    .link_icons(14.0, 4.0)
    .inline_code_bg(p.ink.alpha(0.1))
    .inline_code_font(0.85, 400.0)
    .inline_code_pad(4.0)
    .code_block(p.surface_recessed, p.line)
    .code_block_font(typography::MONO)
    .code_block_padding(14.0, space::SPACE_3)
    .code_block_radius(radius::LG)
    .table_full_width(true)
    .table_rules(p.line)
    .table_row_hover(Some(p.fill_hover))
    .syntax_theme(*theme.syntax)
    .diff(p.diff_add_wash, p.diff_del_wash)
    .diff_text(p.diff_add, p.diff_del)
    .highlight_bg(p.find_match)
    .highlight_current_bg(p.find_current)
    .highlight_current_ring(None)
    .selection(p.selection);

  let teal = p.link;

  let copied = s
    .copied
    .as_ref()
    .filter(|(copied, at)| copied.starts_with(&key) && now - at < State::COPIED)
    .map(|(copied, _)| copied.clone());

  let frame = (key.clone(), copied.clone(), theme.palette);

  let highlights = s.highlights(&key, source);

  let theme = *theme;

  let prefix = key.clone();

  let root = s
    .thread()
    .and_then(|thread| s.model.threads().get(&thread))
    .map(|thread| thread.worktree.clone());

  Markdown::new(source)
    .key(key)
    .style(style)
    .images(s.thumbnails.inline(root.clone()))
    .image_frame(move |image, frame| {
      let Some(picture) = Thumbnails::picture(root.as_deref(), frame.src)
      else {
        return image;
      };

      let image = if picture.video() {
        let [width, _] = frame.image.intrinsic_size().unwrap_or_default();

        el()
          .w_full()
          .max_w(width)
          .child(image.cursor(Cursor::Pointer))
          .child(play_mark::play_mark(48.0, None))
      } else {
        image
      };

      image.on_press(move |s: &mut State| {
        s.open_viewer(vec![picture.clone()], 0);
      })
    })
    .missing_image(MissingImage::AltText)
    .link_style(move |url| {
      local(url).map(|_| {
        (
          Span::new(0, 0).color(teal).weight(500.0),
          LinkPaint::new().underline(teal.alpha(0.4)),
        )
      })
    })
    .on_link_tx(follow)
    .on_link_secondary(options)
    .highlights(highlights)
    .code_frame(move |card, frame| {
      code(&theme, &prefix, card, frame, copied.as_deref())
    })
    .code_frame_key(frame)
    .selectable(true)
    .copy_source(true)
    .wrap_anywhere(true)
}

fn lineage(
  theme: &Theme,
  key: &str,
  label: &str,
  open: &str,
  thread: ThreadId,
) -> El {
  let p = theme.palette;

  row()
    .key(key)
    .w_full()
    .h(work::ROW)
    .gap(space::SPACE_2)
    .center_y()
    .child(icon(&glyph::FORK, 12.0).color(p.ink_tertiary))
    .child(
      text(label.to_owned())
        .font(typography::CAPTION)
        .color(p.ink_tertiary),
    )
    .child(
      Button::new(format!("{key}/open"), open)
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Quiet)
        .build(theme)
        .on_press(move |s: &mut State| s.select(Selection::Thread(thread))),
    )
}

fn note(theme: &Theme, label: &str) -> El {
  row().h(work::ROW).center_y().child(
    text(label.to_owned())
      .font(typography::CAPTION)
      .color(theme.palette.ink_tertiary),
  )
}

fn own(s: &State, run: RunId) -> bool {
  s.model
    .runs()
    .get(&run)
    .is_some_and(|run| s.thread() == Some(run.thread))
}

pub(crate) fn pane(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  now: i64,
) -> Option<El> {
  let own = runs(s, thread)
    .into_iter()
    .filter(|(_, run)| run.thread == thread)
    .collect::<Vec<(RunId, &Run)>>();

  if own.is_empty() {
    return None;
  }

  Some(
    col()
      .key("side-transcript")
      .w_full()
      .px(space::SPACE_4)
      .pt(space::SPACE_4)
      .pb(space::SPACE_10)
      .gap(Block::TURN)
      .children(turns(s, theme, thread, own, now))
      .scroll(ScrollSpec::stick_bottom())
      .clip_fade_linear(0.0, 0.0, 0.0, space::SPACE_10)
      .grow(1.0)
      .shrink()
      .min_h(0.0),
  )
}

fn picture(theme: &Theme, attachment: &Attachment, image: &Image) -> El {
  let width = image.intrinsic_size().map_or(PICTURE, |[width, height]| {
    (PICTURE * width / height).clamp(PICTURE / 2.0, PICTURE * 2.0)
  });

  el()
    .size(width, PICTURE)
    .radius(radius::LG)
    .clip_rounded(radius::LG)
    .fill(theme.palette.surface_soft)
    .pixels_fit(image.pixels(), SurfaceFit::Fill)
    .label(attachment.name().to_owned())
    .help(attachment.to_string())
}

pub(crate) fn prompts(s: &State, thread: ThreadId) -> Vec<(RunId, &Run)> {
  runs(s, thread)
    .into_iter()
    .filter(|(_, run)| match run.origin {
      Origin::Agent { .. } | Origin::Automation { .. } | Origin::User => true,
      Origin::Harness => false,
      Origin::Task { task } => s
        .model
        .tasks()
        .get(&task)
        .is_none_or(|task| task.parent != run.thread),
    })
    .collect()
}

fn run(s: &State, theme: &Theme, id: RunId, run: &Run, now: i64) -> El {
  let p = theme.palette;

  let layout = Layout::new(s, id, run);

  let Layout {
    folds,
    items,
    last,
    running,
    ..
  } = layout;

  let elapsed = s.timings.get(&id).map(|timing| timing.elapsed(now));

  let indexed = layout.indexed();

  let mut blocks = Vec::new();

  if folds {
    let inside = layout.inside();

    let key = format!("run-{id}/fold");

    let open = s.expanded.contains(&key);

    let label = elapsed.map_or_else(
      || "Worked".to_owned(),
      |elapsed| format!("Worked for {}", elapsed.prose()),
    );

    let mut work =
      vec![(Block::Row, work::disclosure(s, theme, key, None, &label))];

    if open {
      work.extend(flow(s, theme, id, &inside, layout, now));
    } else {
      work.extend(inside.iter().rev().find_map(|(index, item)| match item {
        Item::Compaction { state, .. } => Some((
          Block::Row,
          work::compaction(
            theme,
            format!("run-{id}/compaction-{index}"),
            state,
          ),
        )),
        Item::Message { .. }
        | Item::Plan { .. }
        | Item::Retry(_)
        | Item::Thought { .. }
        | Item::ToolCall { .. } => None,
      }));
    }

    blocks.push((
      Block::Row,
      col()
        .key(format!("run-{id}/work"))
        .w_full()
        .fold_glide(motion::SETTLE)
        .children(Block::stack(work)),
    ));

    blocks.push((Block::Rule, hairline(p.line).key(format!("run-{id}/rule"))));

    blocks.extend(indexed.iter().filter_map(|(index, item)| match item {
      Item::Message { text } if Some(*index) == last => Some((
        Block::Prose,
        reply(
          s,
          theme,
          id,
          answer(s, theme, message_key(id, *index), text, false, now),
          text,
          now,
        ),
      )),
      Item::Plan { entries } => Some((
        Block::Row,
        plan::plan(s, theme, format!("run-{id}/plan-{index}"), entries),
      )),
      Item::Compaction { .. }
      | Item::Message { .. }
      | Item::Retry(_)
      | Item::Thought { .. }
      | Item::ToolCall { .. } => None,
    }));

    if last.is_none() {
      blocks.push((
        Block::Row,
        col()
          .key(format!("run-{id}/answer"))
          .w_full()
          .hover_group()
          .child(meta(s, theme, id, None, now)),
      ));
    }
  } else {
    if running {
      blocks.push((Block::Row, working(s, theme, id, elapsed, now)));

      blocks
        .push((Block::Rule, hairline(p.line).key(format!("run-{id}/rule"))));

      if items.is_empty() {
        blocks.push((
          Block::Row,
          row()
            .key(format!("run-{id}/thinking"))
            .h(work::ROW)
            .center_y()
            .child(shimmer::shimmer(
              theme,
              "thinking",
              "Thinking",
              typography::BODY,
            )),
        ));
      }
    }

    blocks.extend(flow(s, theme, id, &indexed, layout, now));

    blocks.extend(
      s.model
        .pending_approvals()
        .filter(|(_, approval)| {
          approval.run == Some(id) && State::asks(approval)
        })
        .map(|(question, _)| {
          (Block::Row, approval::requested(theme, question))
        }),
    );

    blocks.extend(
      s.model
        .pending_approvals()
        .find(|(_, approval)| {
          approval.run == Some(id) && !State::asks(approval)
        })
        .map(|(approval, data)| {
          (Block::Card, approval::approval(s, theme, approval, data))
        }),
    );
  }

  blocks.extend(
    task::tasks(s, theme, id, now)
      .into_iter()
      .map(|task| (Block::Row, task)),
  );

  match &run.state {
    RunState::Completed { .. } => {
      blocks.extend(
        footer(theme, id, run)
          .map(|footer| (Block::Row, footer.key(format!("run-{id}/footer")))),
      );
    }
    RunState::Failed { message } => {
      blocks.push((
        Block::Card,
        failed(
          s,
          theme,
          id,
          message,
          elapsed,
          run.origin != Origin::Harness,
        ),
      ));
    }
    RunState::Limited { message, resets } => {
      blocks.push((
        Block::Card,
        usage_limit::usage_limit(
          s, theme, id, run.thread, message, *resets, now,
        ),
      ));
    }
    RunState::Cancelled => {
      blocks.push((
        Block::Row,
        note(theme, "Cancelled").key(format!("run-{id}/note")),
      ));
    }
    RunState::Queued => {
      blocks.push((
        Block::Row,
        note(theme, "Waiting for the agent").key(format!("run-{id}/waiting")),
      ));
    }
    RunState::Running => {}
  }

  let body = col()
    .w_full()
    .pt(Block::TURN)
    .motion(motion::SETTLE)
    .growth(GrowthSpec::default())
    .children(Block::stack(blocks));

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
        .map_or("a scheduled task", |automation| {
          automation.spec.title.as_str()
        }),
      id,
      &run.prompt,
      now,
    ),
    Origin::Harness => {
      work::notice(theme, format!("run-{id}/woken"), &run.prompt)
    }
    Origin::Task { task } => match s.model.tasks().get(&task) {
      Some(task) if task.parent == run.thread => {
        task::result(s, theme, id, task, now)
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
    .on_layout_tx(move |s: &mut State, [_, top, _, _], tx: &mut Tx| {
      if !s.minimap.place(id, top) {
        tx.live_only();
      }
    })
    .child(head)
    .child(body)
}

fn prompter(s: &State, run: &Run) -> Option<Author> {
  match run.origin {
    Origin::Agent { .. } => Some(Author::Agent),
    Origin::Automation { .. } | Origin::User => Some(Author::You),
    Origin::Harness => None,
    Origin::Task { task } => s
      .model
      .tasks()
      .get(&task)
      .is_none_or(|task| task.parent != run.thread)
      .then_some(Author::Agent),
  }
}

fn runnable(language: Option<&str>, source: &str) -> bool {
  const SHELLS: [&str; 5] = ["bash", "fish", "sh", "shell", "zsh"];

  language.is_some_and(|language| SHELLS.contains(&language))
    && !source.trim().is_empty()
    && !source
      .chars()
      .any(|c| c.is_control() && c != '\n' && c != '\t')
}

fn runs(s: &State, thread: ThreadId) -> Vec<(RunId, &Run)> {
  s.model
    .conversation(thread)
    .into_iter()
    .filter(|(_, run)| run.state != RunState::Queued || s.steering(run))
    .collect()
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
      text(format!("From {}", line::flatten(from)))
        .font(typography::CAPTION)
        .color(theme.palette.ink_tertiary),
    )
    .child(bubble(s, theme, run, prompt, now))
}

fn options(s: &mut State, url: &str, at: PointerPress, tx: &mut Tx) {
  let url = url.to_owned();

  let Some(path) = s.locate(&url) else {
    let menu = PopupMenu::new()
      .item(PopupItem::new("open", "Open link"))
      .item(PopupItem::new("copy", "Copy link"));

    tx.popup_menu(menu, at, move |_: &mut State, picked, tx| match picked {
      Some("copy") => tx.copy(url),
      Some("open") => {
        tx.open_url(&url).ok();
      }
      _ => {}
    });

    return;
  };

  let editor = s.editor();

  let relative = s.relative(s.thread(), &path);

  let turn = s.turn_of(&url);

  let menu = editor
    .map_or_else(PopupMenu::new, |editor| {
      PopupMenu::new()
        .item(PopupItem::new("open", format!("Open in {}", editor.name)))
    })
    .items(
      turn
        .is_some()
        .then(|| PopupItem::new("open-diff", "Open diff")),
    )
    .item(PopupItem::new("reveal", "Reveal in Finder"))
    .separator()
    .item(PopupItem::new("relative", "Copy relative path"))
    .item(PopupItem::new("full", "Copy full path"));

  tx.popup_menu(menu, at, move |s: &mut State, picked, tx| match picked {
    Some("full") => tx.copy(path.to_string()),
    Some("open") => {
      if let Some(editor) = editor {
        editor.open(&path);
      }
    }
    Some("open-diff") => {
      if let Some((run, file)) = turn.clone() {
        s.open_diff(Scope::Turn { run }, Some(file));
      }
    }
    Some("relative") => tx.copy(relative.to_string()),
    Some("reveal") => {
      tx.reveal_path(&path).ok();
    }
    _ => {}
  });
}

fn meta(
  s: &State,
  theme: &Theme,
  id: RunId,
  text: Option<&str>,
  now: i64,
) -> El {
  let at = answered_at(s, id);

  let forkable = s
    .model
    .runs()
    .get(&id)
    .filter(|run| own(s, id) && !run.state.is_active())
    .map(|run| run.thread);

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
        .children(text.map(|text| {
          copy(
            theme,
            format!("run-{id}/copy-reply"),
            text,
            s.copied(&format!("run-{id}/copy-reply"), now),
            "Copy message",
          )
        }))
        .children(text.map(|text| {
          icon_button::tinted(
            theme,
            format!("run-{id}/reply"),
            (&glyph::REPLY, 12.0, theme.palette.ink_secondary),
            24.0,
            "Reply to this response",
          )
          .on_press({
            let text = text.to_owned();
            move |s: &mut State, tx: &mut Tx| {
              let Some(thread) = s.model.runs().get(&id).map(|run| run.thread)
              else {
                return;
              };

              s.within(thread, |s| s.quote(&text));
              tx.focus(s.field_of(thread), false);
            }
          })
        }))
        .children(forkable.map(|thread| {
          icon_button::tinted(
            theme,
            format!("run-{id}/fork"),
            (&glyph::FORK, 12.0, theme.palette.ink_secondary),
            24.0,
            "Fork from this response",
          )
          .on_press(move |s: &mut State| s.fork(thread, Some(id)))
        })),
    )
    .children(at.map(|at| stamp(theme, at, now)))
}

fn message_key(run: RunId, index: usize) -> String {
  format!("run-{run}/message-{index}")
}

fn prompt_key(run: RunId) -> String {
  format!("run-{run}/prompt")
}

fn reply(
  s: &State,
  theme: &Theme,
  id: RunId,
  answer: El,
  text: &str,
  now: i64,
) -> El {
  col()
    .key(format!("run-{id}/answer"))
    .w_full()
    .hover_group()
    .child(answer)
    .child(meta(s, theme, id, Some(text), now))
}

pub(crate) fn said(s: &State) -> Vec<Said<'_>> {
  let mut said = Vec::new();

  for (thread, _) in s.model.threads().iter().filter(|(_, t)| !t.archived) {
    let thread = *thread;

    for (id, run) in runs(s, thread) {
      if run.thread != thread {
        continue;
      }

      if let Some(author) = prompter(s, run) {
        said.push(Said {
          at: id.unix_ms().unwrap_or_default(),
          author,
          site: prompt_key(id),
          text: &run.prompt,
          thread,
        });
      }

      let at = answered_at(s, id).unwrap_or_default();

      for (index, item) in Layout::new(s, id, run).items.iter().enumerate() {
        if let Item::Message { text } = item {
          said.push(Said {
            at,
            author: Author::Agent,
            site: message_key(id, index),
            text,
            thread,
          });
        }
      }
    }
  }

  said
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

  for (id, run) in runs(s, thread) {
    let task = match run.origin {
      Origin::Task { task } => s.model.tasks().get(&task),
      Origin::Agent { .. }
      | Origin::Automation { .. }
      | Origin::Harness
      | Origin::User => None,
    };

    if let Some(task) = task.filter(|task| task.parent == run.thread) {
      sites.push(Site::markdown(
        format!("run-{id}/task-result"),
        task::body(task),
        Vec::new(),
      ));
    } else if run.origin != Origin::Harness {
      sites.push(Site {
        window: clip(&run.prompt).map(|end| (0..end, format!("run-{id}/more"))),
        ..Site::markdown(prompt_key(id), &run.prompt, Vec::new())
      });
    }

    let layout = Layout::new(s, id, run);

    let (items, opens) = if layout.folds {
      (layout.inside(), vec![format!("run-{id}/fold")])
    } else {
      (layout.indexed(), Vec::new())
    };

    for part in Part::split(
      &items,
      Receipt::all(s, id),
      &layout.groups(),
      Step::live(&items, layout.running),
    ) {
      match part {
        Part::Message { index, text } => sites.push(Site::markdown(
          message_key(id, index),
          text,
          opens.clone(),
        )),
        Part::Compaction { .. } | Part::Plan { .. } | Part::Retry { .. } => {}
        Part::Steps { first, steps } => {
          let (steps, opens) = if layout.folds && Step::works(&steps) {
            (
              Step::flatten(steps),
              [opens.clone(), vec![format!("run-{id}/group-{first}")]].concat(),
            )
          } else {
            (steps, opens.clone())
          };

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
      sites.push(Site::markdown(message_key(id, index), text, Vec::new()));
    }
  }

  sites
}

pub(crate) fn transcript(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  now: i64,
) -> El {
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
        .gap(Block::TURN)
        .children(turns(s, theme, thread, runs(s, thread), now)),
    )
    .scroll(ScrollSpec::stick_bottom())
    .on_selection_change(|s: &mut State, change: &SelectionChange, _| {
      s.cite = change
        .selection()
        .filter(|_| !change.dragging)
        .map(|selection| selection.text().trim().to_owned())
        .filter(|text| !text.is_empty());
    })
    .on_scroll_tail_gap_if(BEHIND, |s: &mut State, behind| {
      mem::replace(&mut s.behind, behind) != behind
    })
    .on_scroll_offset({
      let scrolled = s.scrolled.clone();
      move |at: ScrollPos| {
        scrolled.set(if at.offset[1] > 4.0 { 1.0 } else { 0.0 });
      }
    })
    .on_layout(|s: &mut State, [_, top, _, height]: [f32; 4]| {
      s.minimap.resize(top..top + height);
    })
    .clip_fade_linear(0.0, 0.0, 0.0, space::SPACE_10)
    .grow(1.0)
    .shrink()
    .min_h(0.0)
}

const BEHIND: f32 = 96.0;

const CLIPPED: f32 = 176.0;

pub(crate) const COLUMN: f32 = 644.0;

const LINE: usize = 64;

const LONG: usize = 16;

const PICTURE: f32 = 160.0;

const SHOWN: usize = 7;

const WELL: f32 = 160.0;

fn turns(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  runs: Vec<(RunId, &Run)>,
  now: i64,
) -> Vec<El> {
  let threads = s.model.threads();

  let origin = threads.get(&thread).and_then(|thread| thread.fork.as_ref());

  let mut turns = Vec::new();

  for (index, (id, data)) in runs.into_iter().enumerate() {
    if index > 0 && data.opens_session() {
      turns.push(boundary(theme, id));
    }

    turns.push(run(s, theme, id, data, now));

    if let Some(fork) = origin.filter(|fork| fork.runs.last() == Some(&id)) {
      turns.push(lineage(
        theme,
        "forked-from",
        "Forked from conversation",
        "Open source conversation",
        fork.thread,
      ));
    }

    turns.extend(
      threads
        .iter()
        .filter(|(_, other)| {
          other.fork.as_ref().is_some_and(|fork| {
            !fork.side && fork.thread == thread && fork.runs.last() == Some(&id)
          })
        })
        .map(|(child, _)| {
          lineage(
            theme,
            &format!("fork-{child}"),
            "Conversation fork",
            "Open fork",
            *child,
          )
        }),
    );
  }

  turns.extend(
    s.model
      .jobs(thread)
      .map(|(session, jobs)| Jobs::new(jobs).view(s, theme, session, now)),
  );

  turns
}

fn working(
  s: &State,
  theme: &Theme,
  id: RunId,
  elapsed: Option<Elapsed>,
  now: i64,
) -> El {
  let ignored = s.ignored(id, now);

  let label = if ignored {
    "Not responding to stop".to_owned()
  } else if s.stopping(id, now) {
    "Stopping…".to_owned()
  } else {
    elapsed.map_or_else(
      || "Working".to_owned(),
      |elapsed| format!("Working for {}", elapsed.prose()),
    )
  };

  row()
    .key(format!("run-{id}/working"))
    .h(work::ROW)
    .gap(space::SPACE_2)
    .center_y()
    .child(
      text(label)
        .font(typography::BODY)
        .color(theme.palette.ink_secondary),
    )
    .children(ignored.then(|| {
      Button::new("force-stop", "Force stop")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Danger)
        .build(theme)
        .on_press(move |s: &mut State| s.force_stop(id))
    }))
}

pub(crate) fn well(theme: &Theme, key: String, content: String) -> El {
  let p = theme.palette;

  col()
    .key(key)
    .w_full()
    .max_h(WELL)
    .radius(radius::MD)
    .fill(p.surface_recessed)
    .box_shadow(shadow::well(p.line))
    .child(
      text(content)
        .font(typography::MONO)
        .color(p.ink_secondary)
        .wrap_anywhere()
        .selectable(true)
        .w_full()
        .px(space::SPACE_2_5)
        .py(space::SPACE_2),
    )
    .scroll(ScrollSpec::default())
    .scroll_edge_fade(space::SPACE_6)
}

#[cfg(test)]
mod tests {
  #[test]
  fn clip() {
    #[track_caller]
    fn case(prompt: &str, expected: Option<usize>) {
      assert_eq!(super::clip(prompt), expected);
    }

    case("foo", None);
    case(&"\n".repeat(15), None);
    case(&"\n".repeat(16), Some(7));
    case(&"a".repeat(64 * 16), Some(64 * 7));
    case(
      &format!("{}\n{}", "a".repeat(64 * 7), "\n".repeat(9)),
      Some(449),
    );
  }

  #[test]
  fn runnable() {
    #[track_caller]
    fn case(language: Option<&str>, source: &str, expected: bool) {
      assert_eq!(super::runnable(language, source), expected);
    }

    case(Some("sh"), "foo\n\tbar\n", true);
    case(Some("zsh"), "foo", true);
    case(Some("rust"), "foo", false);
    case(None, "foo", false);
    case(Some("sh"), " \n", false);
    case(Some("sh"), "foo\x1b[2Jbar", false);
  }
}

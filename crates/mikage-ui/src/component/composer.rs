use super::*;

pub(crate) const WIDTH: f32 = 744.0;

pub(crate) fn composer(s: &State, theme: &Theme, now: i64) -> El {
  let p = theme.palette;

  let thread = s.thread();

  let running = thread.and_then(|thread| s.running(thread));

  let pending = thread.and_then(|thread| s.pending(thread));

  let shown = s.approval().is_some();

  let strip = match (shown, pending, running) {
    (false, Some(_), _) => Some(held(theme)),
    (false, None, Some(run)) => Some(strip(s, theme, run, now)),
    _ => None,
  };

  let face = match pending.filter(|_| shown) {
    Some((id, data)) => approval::approval(s, theme, id, data, now),
    None => editor(s, theme, running, now),
  };

  let mut card = col()
    .key("composer-card")
    .w_full()
    .radius(radius::XXL)
    .fill(p.surface_float)
    .elevate(&shadow::float(theme.dark))
    .motion(motion::REFLOW);

  if let Some(strip) = strip {
    card = card.child(strip).child(hairline(p.line));
  }

  card.child(face)
}

fn editor(s: &State, theme: &Theme, running: Option<RunId>, now: i64) -> El {
  let p = theme.palette;

  let draft = !s.composer.text.trim().is_empty();

  let placeholder = match (s.offline, s.thread(), running) {
    (true, _, _) => "Offline. Your draft is kept.",
    (false, None, _) => "Describe a task",
    (false, Some(_), Some(_)) => "Running · esc to stop",
    (false, Some(_), None) => "Reply",
  };

  let field = text_input(&s.composer, typography::BODY)
    .key("composer")
    .label("Prompt")
    .placeholder(placeholder, p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .on_edit(|s: &mut State| &mut s.composer)
    .on_submit(|s: &mut State, _| s.submit());

  let state = if s.offline {
    SendState::Empty
  } else {
    SendState::new(
      draft,
      running.is_some(),
      running.is_some_and(|run| s.stopping(run, now)),
    )
  };

  col()
    .w_full()
    .child(
      el()
        .w_full()
        .pt(14.0)
        .px(space::SPACE_3)
        .pb(space::SPACE_1_5)
        .child(auto_grow(field, 1, 10)),
    )
    .child(
      row()
        .w_full()
        .h(40.0)
        .pl(space::SPACE_1_5)
        .pr(space::SPACE_2)
        .pb(space::SPACE_2)
        .gap(space::SPACE_1_5)
        .center_y()
        .child(harness(s, theme))
        .child(el().grow(1.0))
        .children(
          (state == SendState::Send).then(|| keycap::keycap(theme, &["↩"])),
        )
        .child(send(theme, state, running)),
    )
}

fn harness(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let locked = s
    .thread()
    .and_then(|thread| s.session(thread))
    .and_then(|session| s.model.sessions().get(&session))
    .map(|session| session.harness.clone());

  if let Some(harness) = locked {
    return chip::chip(
      theme,
      None,
      harness.to_string(),
      typography::UI_STRONG,
      p.ink_tertiary,
    )
    .px(space::SPACE_1_5)
    .key("harness")
    .help(format!("This thread uses {harness}"));
  }

  let trigger = chip::chip(
    theme,
    None,
    s.harness.to_string(),
    typography::UI_STRONG,
    p.ink_secondary,
  )
  .child(icon(&glyph::CHEVRON_DOWN, 10.0).color(p.ink_tertiary))
  .px(space::SPACE_1_5)
  .key("harness")
  .label("Harness")
  .help("Choose a harness")
  .on_press(|s: &mut State| s.picker = !s.picker);

  let mut container = el().child(trigger);

  if s.picker {
    container = container.child(
      col()
        .key("harnesses")
        .w(260.0)
        .padding(space::SPACE_1)
        .radius(radius::LG)
        .fill(p.surface_raised)
        .elevate(&shadow::pop(theme.dark))
        .pin(Some(0.0), None, None, Some(32.0))
        .children(Harness::builtins().into_iter().map(|harness| {
          let current = harness.name == s.harness;

          let name = harness.name.clone();

          row()
            .key(format!("harness-{}", harness.name))
            .w_full()
            .h(40.0)
            .px(space::SPACE_2)
            .gap(space::SPACE_2)
            .center_y()
            .radius(radius::SM)
            .hover_fill(p.fill_hover)
            .press_fill(p.fill_press)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .child(el().size(16.0, 16.0).center().children(
              current.then(|| icon(&glyph::CHECK, 14.0).color(p.ink)),
            ))
            .child(
              col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .child(
                  text(harness.name.to_string())
                    .font(typography::UI_STRONG)
                    .color(p.ink),
                )
                .child(
                  text(harness.args.last().cloned().unwrap_or_default())
                    .font(typography::CAPTION)
                    .color(p.ink_secondary)
                    .truncate_fade(),
                ),
            )
            .on_press(move |s: &mut State| {
              s.harness = name.clone();
              s.picker = false;
            })
        })),
    );
  }

  container
}

fn held(theme: &Theme) -> El {
  let p = theme.palette;

  row()
    .key("strip")
    .w_full()
    .h(32.0)
    .pl(14.0)
    .pr(space::SPACE_1)
    .gap(space::SPACE_2)
    .center_y()
    .child(status_glyph::status_glyph(theme, Status::NeedsYou))
    .child(text("Waiting for you").font(typography::UI).color(p.ink))
    .child(el().grow(1.0))
    .child(
      Button::new("review", "Review")
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Quiet)
        .keys(&["⌘", "⇧", "A"])
        .build(theme)
        .on_press(|s: &mut State| s.review = true),
    )
}

fn send(theme: &Theme, state: SendState, running: Option<RunId>) -> El {
  let p = theme.palette;

  let arrow = |color: Color| icon(&glyph::ARROW_UP, 14.0).color(color);

  let square = || el().size(10.0, 10.0).radius(2.5).fill(p.on_primary);

  let button = el()
    .size(32.0, 32.0)
    .center()
    .radius(radius::FULL)
    .hover_motion(Anim::INSTANT, Anim::INSTANT);

  match (state, running) {
    (SendState::Busy, _) => button
      .key("send")
      .fill(p.primary)
      .opacity(0.4)
      .help("Wait for the run to finish, or stop it")
      .child(arrow(p.on_primary)),
    (SendState::Empty, _) => button
      .key("send")
      .fill(p.keycap)
      .child(arrow(p.ink_disabled)),
    (SendState::Send, _) => button
      .key("send")
      .fill(p.primary)
      .hover_fill(p.primary_hover)
      .press_fill(p.primary_press)
      .press_scale(motion::PRESS)
      .label("Send")
      .help("Send  ↩")
      .child(arrow(p.on_primary))
      .on_press(|s: &mut State| s.submit()),
    (SendState::Stop, Some(run)) => button
      .key("stop")
      .fill(p.primary)
      .hover_fill(p.primary_hover)
      .press_fill(p.primary_press)
      .press_scale(motion::PRESS)
      .label("Stop")
      .help("Stop  esc")
      .child(square())
      .on_press(move |s: &mut State| s.cancel(run, unix_ms())),
    (SendState::Stop | SendState::Stopping, _) => button
      .key("stop")
      .fill(p.primary)
      .opacity(0.4)
      .help("Stopping…")
      .child(square()),
  }
}

fn strip(s: &State, theme: &Theme, run: RunId, now: i64) -> El {
  let p = theme.palette;

  let data = &s.model.runs()[&run];

  let items = s
    .streams
    .get(&data.session)
    .unwrap_or(&data.transcript)
    .items();

  let elapsed = s
    .timings
    .get(&run)
    .map(|timing| timing.elapsed(now).clock());

  let thinking = matches!(items.last(), Some(Item::Thought { .. }) | None);

  let latest = items.iter().rev().find_map(|item| match item {
    Item::ToolCall { title, .. } => Some(title.clone()),
    _ => None,
  });

  let mut strip = row()
    .key("strip")
    .w_full()
    .h(32.0)
    .px(14.0)
    .gap(space::SPACE_2)
    .center_y()
    .child(status_glyph::status_glyph(theme, Status::Working));

  let dot = || text("·").font(typography::UI).color(p.ink_tertiary);

  if s.stopping(run, now) {
    strip = strip.child(
      text("Stopping…")
        .font(typography::UI)
        .color(p.ink_secondary),
    );
  } else {
    strip = strip.child(shimmer::shimmer(
      theme,
      "status",
      if thinking { "Thinking" } else { "Working" },
      typography::UI,
    ));
  }

  if let Some(elapsed) = elapsed {
    strip = strip.child(dot()).child(
      text(elapsed)
        .font(typography::MONO_SM)
        .color(p.ink_tertiary),
    );
  }

  if !thinking && let Some(latest) = latest {
    strip = strip.child(dot()).child(
      text(latest)
        .font(typography::UI)
        .color(p.ink_secondary)
        .truncate_fade()
        .shrink()
        .min_w(0.0),
    );
  }

  strip.child(el().grow(1.0)).child(
    row()
      .gap(space::SPACE_1_5)
      .center_y()
      .child(keycap::keycap(theme, &["esc"]))
      .child(
        text("to stop")
          .font(typography::CAPTION)
          .color(p.ink_tertiary),
      ),
  )
}

use super::*;

pub(crate) const CARD: &str = "side-composer-card";

pub(crate) const FIELD: &str = "side-composer";

pub(crate) const KEY: &str = "side-chat";

pub(crate) const TRANSCRIPT: &str = "side-transcript";

fn bar(theme: &Theme, thread: ThreadId) -> El {
  row()
    .w_full()
    .h(header::HEIGHT)
    .pl(space::SPACE_4)
    .pr(space::SPACE_3)
    .gap(space::SPACE_1)
    .center_y()
    .window_drag()
    .child(
      text("Side chat")
        .font(typography::UI_STRONG)
        .color(theme.palette.ink)
        .grow(1.0),
    )
    .child(
      icon_button::icon_button(
        theme,
        "side-chat-open",
        &glyph::MAXIMIZE,
        28.0,
        "Open in main view",
      )
      .on_press(move |s: &mut State| s.select(Selection::Thread(thread))),
    )
    .child(
      icon_button::icon_button(
        theme,
        "close-side-chat",
        &glyph::CROSS,
        28.0,
        "Close side chat",
      )
      .on_press(|s: &mut State, tx: &mut Tx| {
        s.close_side_chat();
        tx.focus("composer", false);
      }),
    )
}

fn composer(s: &State, theme: &Theme, thread: ThreadId, now: i64) -> El {
  let p = theme.palette;

  let at = Selection::Thread(thread);

  let draft = s.draft_in(at);

  let editing = s.editing(at).is_some();

  let question = s.question(thread).filter(|_| !editing);

  let running = s.running(thread);

  let placeholder = match (s.offline(), question) {
    (true, _) => "Offline. Your draft is kept.",
    (false, Some((_, approval))) if approval.input => "Type your answer",
    (false, Some(_)) => "Choose an option above",
    (false, None) => "Ask a side question",
  };

  let state = match (s.offline(), editing, draft.has_message()) {
    (true, ..) | (false, true, false) => SendState::Empty,
    (false, true, true) => SendState::Update,
    (false, false, written) => SendState::new(
      written,
      running.is_some(),
      running.is_some_and(|run| s.activity.stopping(run, now)),
    ),
  };

  let send = composer::send(
    theme,
    state,
    running,
    s.preferences.send_key,
    [false, true].map(|alternate| s.follow_up(at, alternate)),
    "Send",
    move |s: &mut State, tx: &mut Tx| submit(s, at, tx),
  );

  let field = text_input(&draft.text, typography::BODY)
    .key(FIELD)
    .label("Side question")
    .placeholder(placeholder, p.ink_tertiary)
    .color(p.ink)
    .w_full()
    .wrap_anywhere()
    .return_inserts_newline(s.preferences.send_key == SendKey::CommandEnter)
    .on_edit(move |s: &mut State| &mut s.draft_in_mut(at).text)
    .on_submit(move |s: &mut State, tx: &mut Tx| submit(s, at, tx));

  #[cfg(not(target_arch = "wasm32"))]
  let field = field
    .on_input_paste(move |s: &mut State, content, _| s.paste_file(at, content));

  let strip = composer::fresh(s, theme, at)
    .into_iter()
    .flat_map(|strip| [strip, hairline(p.line)]);

  let docked = composer::menu(s, theme, at).or_else(|| {
    question
      .map(|(id, approval)| approval::question(s, theme, id, approval, false))
  });

  let card = col()
    .key(CARD)
    .w_full()
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::float(theme.palette))
    .children(strip)
    .child(
      row()
        .w_full()
        .pl(space::SPACE_4)
        .pr(space::SPACE_2)
        .py(space::SPACE_2)
        .gap(space::SPACE_2)
        .items_end()
        .child(
          col()
            .flex_w()
            .py(space::SPACE_1)
            .children(composer::staged(s, theme, at))
            .child(auto_grow(field, 1, 9))
            .cursor(Cursor::Text)
            .on_press(|_: &mut State, tx: &mut Tx| {
              tx.focus(FIELD, false);
            }),
        )
        .child(send.key("side-send")),
    );

  let open = s.picker().is_some_and(|picker| picker.at == at);

  col()
    .w_full()
    .px(space::SPACE_4)
    .pb(space::SPACE_4)
    .children(composer::queued(s, theme, thread))
    .children(docked)
    .child(popover::popover(s, theme, open, card))
}

pub(crate) fn escape(
  s: &mut State,
  thread: ThreadId,
  now: i64,
  tx: &mut Tx,
) -> bool {
  if s.cancel_edit(thread) {
    return true;
  }

  if let Some(run) = s
    .running(thread)
    .filter(|run| !s.activity.stopping(*run, now))
  {
    s.stop(run, now);
    return true;
  }

  s.close_side_chat();

  tx.focus("composer", false);

  true
}

pub(crate) fn side_chat(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  width: f32,
  now: i64,
) -> El {
  let p = theme.palette;

  let transcript =
    transcript::pane(s, theme, thread, now).unwrap_or_else(|| {
      col()
        .key("side-chat-empty")
        .w_full()
        .grow(1.0)
        .px(space::SPACE_6)
        .center()
        .child(
          text(
            "The agent knows this thread so far. Nothing here is added to it.",
          )
          .font(typography::CAPTION)
          .color(p.ink_tertiary)
          .align(Align::Center)
          .wrap(),
        )
    });

  col()
    .key(KEY)
    .w(width)
    .h_full()
    .min_h(0.0)
    .fill(p.bg_page)
    .child(bar(theme, thread))
    .child(transcript)
    .child(composer(s, theme, thread, now))
}

fn submit(s: &mut State, at: Selection, tx: &mut Tx) {
  s.submit(at, false, tx);

  tx.scroll_to_bottom(TRANSCRIPT);
}

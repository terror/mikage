use super::*;

const CARD: f32 = 320.0;

const COLUMN: f32 = 24.0;

const FEW: usize = 6;

const GUTTER: f32 = space::SPACE_12;

const LINE: f32 = 16.0;

const LINGER: Duration = Duration::from_millis(150);

const SHORTEST: f32 = 64.0;

const TICK: f32 = 10.0;

pub(crate) fn beside(s: &State, run: RunId, forward: bool) -> Option<RunId> {
  let turns = turns(s);

  let at = turns.iter().position(|(id, _)| *id == run)?;

  let at = if forward {
    at.checked_add(1)?
  } else {
    at.checked_sub(1)?
  };

  turns.get(at).map(|(id, _)| *id)
}

fn card(s: &State, theme: &Theme, peek: Peek) -> Option<El> {
  let p = theme.palette;

  let run = s.model.runs().get(&peek.run)?;

  let prompt = line::flatten(&run.message());

  let reply = reply(s, peek.run, run);

  let step = |key: &str, glyph: &'static Icon, action: Action, forward| {
    let beside = beside(s, peek.run, forward);

    let color = if beside.is_some() {
      p.ink_secondary
    } else {
      p.ink_disabled
    };

    let button = icon_button::tinted(
      theme,
      key,
      (glyph, 14.0, color),
      COLUMN,
      action.spec().title,
    );

    match beside {
      Some(run) => {
        button.on_press(move |s: &mut State, tx: &mut Tx| jump(s, run, tx))
      }
      None => button.disabled(true),
    }
  };

  let message = col()
    .key("minimap-jump")
    .grow(1.0)
    .shrink()
    .min_w(0.0)
    .h_full()
    .justify_center()
    .px(space::SPACE_2)
    .gap(space::SPACE_1)
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .label(label(run))
    .child(
      text(prompt)
        .font(typography::UI_STRONG)
        .color(p.ink)
        .max_lines(if reply.is_some() { 1 } else { 3 }),
    )
    .children(reply.map(|reply| {
      el()
        .w_full()
        .max_h(2.0 * LINE)
        .clip_rounded(0.0)
        .inert()
        .child(
          Markdown::new(reply)
            .key("minimap-reply")
            .style(
              MarkdownStyle::from_kit(theme.kit)
                .text(p.ink_secondary)
                .body_font(typography::CAPTION)
                .link(p.ink_secondary)
                .inline_code_bg(p.ink.alpha(0.1))
                .paragraph_margin(0.0, 0.0),
            )
            .build(theme.kit)
            .w_full(),
        )
    }))
    .on_press(move |s: &mut State, tx: &mut Tx| jump(s, peek.run, tx));

  Some(
    row()
      .key("minimap-card")
      .w(CARD)
      .h(72.0)
      .padding(space::SPACE_1)
      .gap(space::SPACE_1)
      .center_y()
      .radius(radius::LG)
      .fill(p.surface_float)
      .elevate(&shadow::pop(theme.palette))
      .anchored(
        format!("turn-{}", peek.tick),
        Side::Right,
        Align::Center,
        space::SPACE_1,
      )
      .anchored_in("reader")
      .cursor(Cursor::Default)
      .on_press(|_: &mut State| {})
      .child(message)
      .child(
        col()
          .child(step(
            "minimap-previous",
            &glyph::CHEVRON_UP,
            Action::PreviousTurn,
            false,
          ))
          .child(step(
            "minimap-next",
            &glyph::CHEVRON_DOWN,
            Action::NextTurn,
            true,
          )),
      ),
  )
}

pub(crate) fn jump(s: &mut State, run: RunId, tx: &mut Tx) {
  s.minimap.jumped = Some(run);

  if let Some(peek) = &mut s.minimap.peek {
    peek.run = run;
  }

  tx.release_stick_bottom("transcript");

  tx.scroll_key_to(format!("run-{run}"), Minimap::LEAD);
}

fn label(run: &Run) -> String {
  format!("Jump to message: {}", line::flatten(&run.message()))
}

pub(crate) fn minimap(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let turns = turns(s);

  let roomy = rune::memo::layout_with("transcript", |[_, _, width, _]| {
    width >= transcript::COLUMN + 2.0 * GUTTER
  });

  if turns.len() < 2 || s.frame.narrow() || roomy != Some(true) {
    return None;
  }

  let current = turn(s);

  let peek = s
    .minimap
    .peek
    .filter(|peek| turns.iter().any(|(id, _)| *id == peek.run));

  let ticks = turns.iter().map(|&(id, run)| {
    let (width, color) = if peek.is_some_and(|peek| peek.run == id) {
      (space::SPACE_4, p.ink)
    } else if current == Some(id) {
      (space::SPACE_3, p.ink)
    } else {
      (space::SPACE_2, p.ink_disabled)
    };

    row()
      .key(format!("turn-{id}"))
      .w_full()
      .h(TICK)
      .shrink()
      .min_h(0.0)
      .pl(space::SPACE_2)
      .center_y()
      .label(label(run))
      .child(el().w(width).h(2.0).radius(radius::FULL).fill(color))
      .on_hover(move |s: &mut State| {
        s.minimap.peek = Some(Peek { run: id, tick: id });
      })
      .on_press(move |s: &mut State, tx: &mut Tx| jump(s, id, tx))
  });

  Some(
    col()
      .pin(Some(0.0), Some(0.0), None, Some(0.0))
      .w(COLUMN)
      .py(space::SPACE_12)
      .justify_center()
      .child(
        col()
          .key("minimap")
          .w_full()
          .shrink()
          .min_h(if turns.len() > FEW { SHORTEST } else { 0.0 })
          .children(ticks)
          .children(peek.and_then(|peek| card(s, theme, peek)))
          .hover_delays(Duration::ZERO, LINGER)
          .on_hover_change(|s: &mut State, inside, _: &mut Tx| {
            if !inside {
              s.minimap.peek = None;
            }
          }),
      ),
  )
}

fn reply<'a>(s: &'a State, id: RunId, run: &'a Run) -> Option<&'a str> {
  Layout::new(s, id, run)
    .items
    .iter()
    .rev()
    .find_map(|item| match item {
      Item::Message { text } => text.trim_start().split("\n\n").next(),
      Item::Compaction { .. }
      | Item::Plan { .. }
      | Item::Retry(_)
      | Item::Thought { .. }
      | Item::ToolCall { .. } => None,
    })
    .filter(|reply| !reply.is_empty())
}

pub(crate) fn step(s: &State, forward: bool) -> Option<RunId> {
  beside(s, turn(s)?, forward)
}

pub(crate) fn turn(s: &State) -> Option<RunId> {
  let turns = turns(s);

  if let Some(jumped) = s.minimap.jumped
    && s.minimap.shown(jumped)
    && turns.iter().any(|(id, _)| *id == jumped)
  {
    return Some(jumped);
  }

  let turn = if s.behind {
    turns
      .iter()
      .rfind(|(id, _)| s.minimap.passed(*id))
      .or(turns.first())
  } else {
    turns.last()
  };

  turn.map(|(id, _)| *id)
}

fn turns(s: &State) -> Vec<(RunId, &Run)> {
  s.thread()
    .map_or_else(Vec::new, |thread| transcript::prompts(s, thread))
}

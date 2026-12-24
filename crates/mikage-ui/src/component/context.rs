use super::*;

const FULL: u64 = 90;

const HIGH: u64 = 80;

const NUMBERS: TextStyle = typography::UI_STRONG.features("'tnum' 1");

const RADIUS: f32 = 6.0;

pub(crate) const SIZE: f32 = 28.0;

const SLOT: f32 = 16.0;

const WIDTH: f32 = 232.0;

fn arc(fill: u8) -> Option<String> {
  let center = SLOT / 2.0;

  match fill {
    0 => None,
    1..=99 => {
      let (sin, cos) = (f32::from(fill) / 100.0 * TAU).sin_cos();

      Some(format!(
        "M{center} {}A{RADIUS} {RADIUS} 0 {} 1 {} {}",
        center - RADIUS,
        u8::from(fill > 50),
        center + RADIUS * sin,
        center - RADIUS * cos,
      ))
    }
    100.. => Some(status_glyph::circle(center, center, RADIUS)),
  }
}

fn card(
  s: &State,
  theme: &Theme,
  thread: ThreadId,
  window: ContextWindow,
  percent: u64,
) -> El {
  let p = theme.palette;

  let spent = Spent::new(&s.model, thread);

  let header = row()
    .w_full()
    .center_y()
    .child(
      text("Context")
        .font(typography::UI_STRONG)
        .color(p.ink)
        .grow(1.0),
    )
    .child(text(format!("{percent}%")).font(NUMBERS).color(p.ink));

  let tokens = |label, count| {
    line(theme, label, usage::compact(count))
      .child(text(" tokens").font(typography::UI).color(p.ink_tertiary))
  };

  let window = rows([
    header,
    limits::bar(theme, fill(percent).into(), None, tone(theme, percent), 3.0),
    tokens("Used", window.used),
    tokens("Left", window.size.saturating_sub(window.used)),
    tokens("Window", window.size),
  ]);

  let turn = [
    ("Input", spent.turn.input + spent.turn.cache_write),
    ("Cached", spent.turn.cache_read),
    ("Output", spent.turn.output),
  ]
  .into_iter()
  .filter(|(_, count)| *count > 0)
  .map(|(label, count)| tokens(label, count))
  .collect::<Vec<El>>();

  let turn = (!turn.is_empty()).then(|| {
    rows([text("Last turn")
      .font(typography::CAPTION)
      .color(p.ink_tertiary)])
    .children(turn)
  });

  let cost = (!spent.cost.is_empty())
    .then(|| line(theme, "Thread cost", usage::money(&spent.cost)));

  let advice = (percent >= HIGH
    && s
      .commands(s.selection)
      .is_some_and(|commands| commands.iter().any(|c| c.name == "compact")))
  .then(|| {
    text("Send /compact to free up space.")
      .font(typography::CAPTION)
      .color(p.ink_secondary)
      .wrap()
      .w_full()
  });

  let seam = (turn.is_some() || cost.is_some()).then(|| hairline(p.line));

  col()
    .key("context-card")
    .w(WIDTH)
    .padding(space::SPACE_3)
    .gap(space::SPACE_2_5)
    .radius(radius::LG)
    .fill(p.surface_float)
    .elevate(&shadow::pop(theme.palette))
    .anchored("context", Side::Top, Align::Center, 6.0)
    .inert()
    .child(window)
    .children(seam)
    .children(turn)
    .children(cost)
    .children(advice)
}

pub(crate) fn context(s: &State, theme: &Theme) -> Option<El> {
  let thread = s.thread()?;

  let window = s.model.context(thread)?;

  let percent = window.percent()?;

  let trigger = el()
    .key("context")
    .size(SIZE, SIZE)
    .center()
    .radius(radius::MD)
    .cursor(Cursor::Default)
    .role("meter")
    .label(format!(
      "Context: {percent}% used, {} of {} tokens",
      usage::compact(window.used),
      usage::compact(window.size),
    ))
    .focusable(true)
    .keyboard_focus_only()
    .focus_ring(2.0, 2.0, theme.palette.focus)
    .preserve_focus_on_press(true)
    .on_focus_change(|s: &mut State, focused, tx| {
      let now = tx.clock();

      s.hint(
        if focused {
          TooltipEvent::Focus { now }
        } else {
          TooltipEvent::Blur { now }
        },
        tx,
      );
    })
    .on_hover_change(|s: &mut State, hovered, tx| {
      let now = tx.clock();

      s.hint(
        if hovered {
          TooltipEvent::TriggerEnter { now }
        } else {
          TooltipEvent::TriggerLeave { now }
        },
        tx,
      );
    })
    .child(ring(theme, percent));

  let container = el().child(trigger);

  if !s.context_hint.is_open() {
    return Some(container);
  }

  Some(container.portal("overlay", card(s, theme, thread, window, percent)))
}

fn fill(percent: u64) -> u8 {
  u8::try_from(percent).map_or(100, |percent| percent.min(100))
}

fn line(theme: &Theme, label: &str, value: String) -> El {
  let p = theme.palette;

  row()
    .w_full()
    .center_y()
    .child(
      text(label.to_owned())
        .font(typography::UI)
        .color(p.ink_secondary)
        .grow(1.0),
    )
    .child(text(value).font(NUMBERS).color(p.ink))
}

fn ring(theme: &Theme, percent: u64) -> El {
  const STROKE: f32 = 2.0;

  let center = SLOT / 2.0;

  let track = Shape::new().view_box(SLOT, SLOT).stroke_svg(
    &status_glyph::circle(center, center, RADIUS),
    STROKE,
    LineCap::Butt,
    theme.palette.line_strong,
  );

  let shape = match arc(fill(percent)) {
    Some(arc) => {
      track.stroke_svg(&arc, STROKE, LineCap::Butt, tone(theme, percent))
    }
    None => track,
  };

  canvas(shape).size(SLOT, SLOT)
}

fn rows(rows: impl IntoIterator<Item = El>) -> El {
  col().w_full().gap(space::SPACE_1_5).children(rows)
}

fn tone(theme: &Theme, percent: u64) -> Color {
  let p = theme.palette;

  match percent {
    0..HIGH => p.ink_secondary,
    HIGH..FULL => p.signal_connecting,
    FULL.. => p.danger,
  }
}

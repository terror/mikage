use super::*;

const INDENT: f32 = 12.0;

const META: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);

const TITLE: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

pub(crate) const COLLAPSE: f32 = 0.25;

pub(crate) const MIN_WIDTH: f32 = 208.0;

pub(crate) const ROOM: f32 = 640.0;

pub(crate) const WIDTH: f32 = 256.0;

fn path(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  row().w_full().px(space::SPACE_2).pb(space::SPACE_2).child(
    row()
      .w_full()
      .h(30.0)
      .pl(space::SPACE_2)
      .gap(space::SPACE_2)
      .center_y()
      .radius(radius::SM)
      .hover_fill(p.fill_hover)
      .hover_motion(Anim::INSTANT, Anim::INSTANT)
      .focus_within_ring(0.5, -0.5, p.focus)
      .child(
        el()
          .size(14.0, 14.0)
          .center()
          .child(icon(&glyph::FOLDER, 14.0).color(p.ink_tertiary)),
      )
      .child(
        text_input(&s.path, typography::UI)
          .key("path")
          .label("Project path")
          .placeholder("Open a folder by path", p.ink_tertiary)
          .color(p.ink)
          .grow(1.0)
          .shrink()
          .min_w(0.0)
          .py(space::SPACE_2)
          .pr(space::SPACE_2)
          .on_edit(|s: &mut State| &mut s.path)
          .on_submit(|s: &mut State, _| s.open_project()),
      ),
  )
}

fn now_row(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let selected = s.selection == Selection::Now;

  let board = s.board(unix_ms());

  let waiting = board
    .iter()
    .filter(|(lane, ..)| *lane == Lane::NeedsYou)
    .count();

  let working = board
    .iter()
    .filter(|(lane, ..)| *lane == Lane::Working)
    .count();

  let trailing = if waiting > 0 {
    Some(
      el()
        .h(18.0)
        .px(6.0)
        .center()
        .radius(radius::FULL)
        .fill(p.blush_wash)
        .child(
          text(waiting.to_string())
            .font(typography::LABEL)
            .color(p.blush),
        ),
    )
  } else if working > 0 {
    Some(
      text(working.to_string())
        .font(typography::MONO_SM)
        .color(p.ink_tertiary),
    )
  } else {
    None
  };

  row()
    .key("now-row")
    .w_full()
    .h(32.0)
    .px(space::SPACE_2)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::SM)
    .fill(if selected {
      p.fill_selected
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(if selected {
      p.fill_selected
    } else {
      p.fill_hover
    })
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .help("Now  ⌘0")
    .child(
      canvas(
        Shape::new()
          .view_box(14.0, 14.0)
          .stroke_svg(
            &status_glyph::circle(7.0, 7.0, 5.0),
            1.0,
            LineCap::Round,
            p.ink_secondary,
          )
          .fill_svg(&status_glyph::circle(7.0, 7.0, 2.0), p.ink_secondary),
      )
      .size(14.0, 14.0),
    )
    .child(
      text("Now")
        .font(if selected {
          typography::UI_STRONG
        } else {
          typography::UI
        })
        .color(if selected { p.ink_strong } else { p.ink })
        .grow(1.0),
    )
    .children(trailing)
    .on_press(|s: &mut State| s.select(Selection::Now))
}

pub(crate) fn badge(theme: &Theme, name: &str) -> El {
  let p = theme.palette;

  let initial = name
    .chars()
    .next()
    .map_or_else(String::new, |initial| initial.to_uppercase().to_string());

  el()
    .size(14.0, 14.0)
    .center()
    .radius(3.5)
    .fill(p.fill_selected)
    .child(
      text(initial)
        .font(TextStyle::new(8.5, 700.0).lh(10.0))
        .color(p.ink_secondary),
    )
}

fn footer(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let connected = s.connection.is_some() || s.mode == Mode::Scene;

  let word = if connected {
    "Connected"
  } else if s.offline() {
    "Offline"
  } else if s.link == Link::Unreachable {
    "Not connected"
  } else {
    "Connecting…"
  };

  let dot = el().size(6.0, 6.0).radius(radius::FULL);

  let dot = if connected {
    dot.fill(p.signal_connected)
  } else if s.offline() || s.link == Link::Unreachable {
    dot.fill(p.danger)
  } else {
    dot.fill(p.signal_connecting).looping(LoopSpec::opacity(
      motion::BREATHE_PERIOD,
      0.0,
      motion::BREATHE_LOW,
      1.0,
    ))
  };

  let closed = s.recent(true).len();

  col()
    .w_full()
    .px(space::SPACE_2)
    .pb(space::SPACE_2)
    .child(
      row()
        .key("settled")
        .w_full()
        .h(32.0)
        .px(space::SPACE_2_5)
        .gap(space::SPACE_1_5)
        .center_y()
        .radius(radius::SM)
        .hover_fill(p.fill_hover)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .child(
          text("Settled")
            .font(typography::LABEL)
            .color(p.ink_secondary)
            .grow(1.0),
        )
        .child(
          text(closed.to_string())
            .font(typography::CAPTION)
            .color(p.ink_secondary),
        )
        .child({
          let chevron = icon(&glyph::CHEVRON, 12.0).color(p.ink_tertiary);
          if s.settled == Visibility::Shown {
            chevron.rotate(FRAC_PI_2)
          } else {
            chevron
          }
        })
        .on_press(|s: &mut State| s.settled = s.settled.toggle()),
    )
    .child(
      row()
        .key("sidebar-footer")
        .w_full()
        .h(32.0)
        .gap(space::SPACE_1)
        .center_y()
        .child(
          icon_button::icon_button(
            theme,
            "settings",
            &glyph::SETTINGS,
            28.0,
            "Settings  ⌘,",
          )
          .size(32.0, 32.0)
          .radius(radius::MD)
          .on_press(|s: &mut State| s.settings = Some(Pane::General)),
        )
        .child(el().grow(1.0))
        .child(
          row()
            .key("connection")
            .h(32.0)
            .min_w(32.0)
            .px(if connected { 0.0 } else { space::SPACE_2_5 })
            .gap(space::SPACE_1_5)
            .center()
            .label(word)
            .help(format!("{word} · {}", s.address()))
            .child(el().size(14.0, 14.0).center().child(dot))
            .children((!connected).then(|| {
              text(word).font(typography::CAPTION).color(p.ink_tertiary)
            })),
        ),
    )
}

fn search(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let action = |key: &str, glyph: &'static Icon, help: &str| {
    icon_button::icon_button(theme, key, glyph, 28.0, help).radius(radius::MD)
  };

  row()
    .key("search-row")
    .w_full()
    .h(28.0)
    .mb(space::SPACE_2_5)
    .gap(space::SPACE_0_5)
    .center_y()
    .child(
      row()
        .key("search")
        .h_full()
        .grow(1.0)
        .px(space::SPACE_2)
        .gap(space::SPACE_2)
        .center_y()
        .radius(radius::MD)
        .hover_fill(p.fill_hover)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .help("Search  ⌘K")
        .child(icon(&glyph::SEARCH, 16.0).color(p.ink_secondary))
        .child(text("Search").font(typography::BODY).color(p.ink_secondary))
        .on_press(|s: &mut State, tx: &mut Tx| s.open_palette(None, tx)),
    )
    .child(
      action("add-project", &glyph::FOLDER, "Open a folder")
        .fill(if s.adding == Visibility::Shown {
          p.fill_hover
        } else {
          Color::TRANSPARENT
        })
        .on_press(|s: &mut State, tx: &mut Tx| {
          s.adding = s.adding.toggle();
          if s.adding == Visibility::Shown {
            tx.focus_when_shown("path", false);
          }
        }),
    )
    .children(s.project().map(|project| {
      action("new-thread", &glyph::COMPOSE, "New thread  ⌘N").on_press(
        move |s: &mut State| {
          s.select(Selection::Project(project));
        },
      )
    }))
}

pub(crate) fn sidebar(
  s: &State,
  theme: &Theme,
  inset: f32,
  now: i64,
  width: f32,
) -> El {
  let p = theme.palette;

  let mut list = col()
    .key("threads")
    .w_full()
    .px(space::SPACE_2)
    .pt(space::SPACE_2_5)
    .pb(space::SPACE_4)
    .gap(space::SPACE_0_5)
    .child(search(s, theme))
    .children(
      (s.adding == Visibility::Shown || s.model.projects().is_empty())
        .then(|| path(s, theme)),
    )
    .child(now_row(s, theme))
    .child(el().key("now-gap").h(space::SPACE_2))
    .children(s.recent(false).into_iter().map(|(thread, status)| {
      thread_row(s, theme, "thread", thread, status, now)
    }));

  if s.settled == Visibility::Shown {
    list = list
      .child(
        text("Settled")
          .key("settled-heading")
          .font(typography::LABEL)
          .color(p.ink_tertiary)
          .px(space::SPACE_2_5)
          .pt(space::SPACE_4)
          .pb(space::SPACE_1),
      )
      .children(s.recent(true).into_iter().map(|(thread, status)| {
        thread_row(s, theme, "thread", thread, status, now)
      }));
  }

  col()
    .key("sidebar")
    .w(width)
    .h_full()
    .min_h(0.0)
    .fill(p.bg_sidebar)
    .child(
      row()
        .key("sidebar-titlebar")
        .w_full()
        .h(header::HEIGHT)
        .pl(inset + space::SPACE_4)
        .pr(space::SPACE_2)
        .gap(space::SPACE_2)
        .center_y()
        .window_drag()
        .child(logo::logo(16.0, p.ink_strong, p.bg_sidebar, p.logo_cheek))
        .child(text("mikage").font(TITLE).color(p.ink_secondary).grow(1.0))
        .child(
          icon_button::icon_button(
            theme,
            "hide-sidebar",
            &glyph::SIDEBAR,
            28.0,
            "Hide sidebar  ⌘B",
          )
          .radius(radius::MD)
          .on_press(|s: &mut State| s.sidebar = Visibility::Hidden),
        ),
    )
    .child(
      list
        .scroll(ScrollSpec::default())
        .grow(1.0)
        .shrink()
        .min_h(0.0),
    )
    .child(footer(s, theme))
}

pub(crate) fn thread_row(
  s: &State,
  theme: &Theme,
  prefix: &str,
  id: ThreadId,
  status: Status,
  now: i64,
) -> El {
  let p = theme.palette;

  let thread = &s.model.threads()[&id];

  let depth = u16::try_from(
    std::iter::successors(thread.parent, |parent| {
      s.model
        .threads()
        .get(parent)
        .and_then(|thread| thread.parent)
    })
    .count(),
  )
  .unwrap_or_default();

  let selected = s.selection == Selection::Thread(id);

  let project = s
    .model
    .projects()
    .get(&thread.project)
    .map_or("", |project| project.name.as_str());

  let (meta, color) = match status {
    Status::NeedsYou => s
      .pending(id)
      .and_then(|(approval, _)| s.asked.get(&approval))
      .map_or_else(
        || (String::new(), p.ink_secondary),
        |asked| (Elapsed::between(*asked, now).clock(), p.ink_strong),
      ),
    Status::Working => s
      .running(id)
      .and_then(|run| s.timings.get(&run))
      .map_or_else(
        || (String::new(), p.ink_secondary),
        |timing| (timing.elapsed(now).clock(), p.ink_secondary),
      ),
    _ => (
      Elapsed::between(s.active_at(id), now).ago(),
      p.ink_secondary,
    ),
  };

  let meta = if matches!(status, Status::NeedsYou | Status::Working) {
    text(meta).font(typography::MONO_SM).color(color)
  } else {
    text(meta).font(META).color(color)
  };

  let open = thread.state != ThreadState::Closed;

  let settle = open.then(|| {
    row()
      .key(format!("settle-{id}"))
      .h(20.0)
      .px(space::SPACE_1_5)
      .center_y()
      .radius(radius::SM)
      .fill(p.bg_sidebar)
      .hover_fill(p.fill_hover)
      .hover_motion(Anim::INSTANT, Anim::INSTANT)
      .group_opacity(0.0, 1.0)
      .label("Settle thread")
      .help("Settle thread")
      .child(text("Settle").font(META).color(p.ink_secondary))
      .on_press(move |s: &mut State| s.close(id))
      .pin(None, Some(8.0), Some(6.0), None)
  });

  let pin = thread.pinned.then(|| {
    el()
      .key(format!("unpin-{id}"))
      .size(12.0, 12.0)
      .center()
      .hover_group()
      .label("Unpin thread")
      .help("Unpin thread")
      .child(
        icon(&glyph::PIN, 12.0)
          .color(p.ink_tertiary)
          .group_opacity(1.0, 0.0),
      )
      .child(
        icon(&glyph::PIN_OFF, 12.0)
          .color(p.ink)
          .group_opacity(0.0, 1.0)
          .pin(Some(0.0), Some(0.0), None, None),
      )
      .on_press(move |s: &mut State| s.pin(id))
  });

  let title = if s.renaming == Some((id, Place::Sidebar)) {
    thread_menu::title(s, theme, TITLE).w_full()
  } else {
    text(thread.title.clone())
      .font(TITLE)
      .color(if selected { p.ink_strong } else { p.ink })
      .truncate_fade()
      .w_full()
  };

  let word = match status {
    Status::Idle if thread.harness.is_none() => "New",
    status => status.word(),
  };

  col()
    .key(format!("{prefix}-{id}"))
    .w_full()
    .pt(space::SPACE_2_5)
    .pb(space::SPACE_2)
    .pl(space::SPACE_2_5 + INDENT * f32::from(depth))
    .pr(space::SPACE_2_5)
    .gap(space::SPACE_1)
    .radius(radius::SM)
    .fill(if selected {
      p.fill_selected
    } else {
      Color::TRANSPARENT
    })
    .hover_fill(if selected {
      p.fill_selected
    } else {
      p.fill_hover
    })
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .hover_group()
    .child(
      row()
        .w_full()
        .h(16.0)
        .gap(space::SPACE_2)
        .center_y()
        .child(badge(theme, project))
        .children(pin)
        .child(
          text(project.to_owned())
            .font(META)
            .color(p.ink_secondary)
            .truncate_fade()
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        )
        .child(meta),
    )
    .child(title)
    .child(
      row()
        .w_full()
        .h(16.0)
        .gap(space::SPACE_1_5)
        .center_y()
        .child(
          el()
            .size(14.0, 14.0)
            .center()
            .child(status_glyph::status_glyph(theme, status)),
        )
        .child(
          text(word)
            .font(META)
            .color(p.ink_secondary)
            .truncate_fade()
            .grow(1.0)
            .shrink()
            .min_w(0.0),
        )
        .children(
          thread
            .harness
            .as_ref()
            .map(|harness| brand::mark(theme, harness, 12.0)),
        ),
    )
    .children(settle)
    .on_press(move |s: &mut State| s.select(Selection::Thread(id)))
    .on_double_press(move |s: &mut State, tx: &mut Tx| {
      s.rename(id, Place::Sidebar, tx);
    })
    .on_secondary_press(move |s: &mut State, press, tx| {
      thread_menu::open(s, id, Place::Sidebar, press, tx);
    })
}

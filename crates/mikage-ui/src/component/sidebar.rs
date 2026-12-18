use super::*;

const INDENT: f32 = 16.0;

pub(crate) const WIDTH: f32 = 256.0;

fn footer(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let breathing = |word: &'static str| {
    (
      word,
      el()
        .size(6.0, 6.0)
        .radius(radius::FULL)
        .box_shadow(shadow::ring(p.ink_tertiary))
        .looping(LoopSpec::opacity(
          motion::BREATHE_PERIOD,
          0.0,
          motion::BREATHE_LOW,
          1.0,
        )),
    )
  };

  let (word, dot) = if s.connection.is_some() {
    (
      "Connected",
      el()
        .size(6.0, 6.0)
        .radius(radius::FULL)
        .fill(p.ink_tertiary),
    )
  } else if s.offline {
    breathing("Offline")
  } else {
    breathing("Connecting…")
  };

  let (mut working, mut waiting) = (0, 0);

  for thread in s.model.threads().keys() {
    match Status::of_thread(s, *thread) {
      Status::NeedsYou => waiting += 1,
      Status::Working => working += 1,
      _ => {}
    }
  }

  let counts = [(Status::NeedsYou, waiting), (Status::Working, working)]
    .into_iter()
    .filter(|(_, count)| *count > 0)
    .map(|(status, count)| {
      row()
        .gap(space::SPACE_0_5)
        .center_y()
        .help(format!("{count} {}", status.word().to_lowercase()))
        .child(
          text(count.to_string())
            .font(typography::MONO_SM)
            .color(p.ink_tertiary),
        )
        .child(status_glyph::still(theme, status))
    });

  col().w_full().child(hairline(p.line)).child(
    row()
      .key("connection")
      .w_full()
      .h(40.0)
      .pl(space::SPACE_4 - 2.0)
      .pr(space::SPACE_4)
      .gap(space::SPACE_1_5)
      .center_y()
      .child(logo::logo(18.0, p.ink_strong, p.bg_sidebar, p.logo_cheek))
      .child(
        text("mikage")
          .font(typography::UI_STRONG)
          .color(p.ink_secondary),
      )
      .child(el().grow(1.0))
      .child(row().gap(space::SPACE_2).center_y().children(counts))
      .child(
        el()
          .size(14.0, 14.0)
          .center()
          .ml(space::SPACE_1_5)
          .label(word)
          .help(format!("{word} · {}", Backend::address()))
          .child(dot),
      ),
  )
}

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

fn project(
  s: &State,
  theme: &Theme,
  id: ProjectId,
  first: bool,
  now: i64,
) -> El {
  let p = theme.palette;

  let project = &s.model.projects()[&id];

  let header = row()
    .key(format!("project-{id}"))
    .w_full()
    .h(28.0)
    .mt(if first { 0.0 } else { space::SPACE_5 })
    .pl(space::SPACE_2)
    .pr(space::SPACE_1)
    .center_y()
    .radius(radius::SM)
    .hover_group()
    .help(project.root.to_string())
    .child(
      text(project.name.clone())
        .font(typography::LABEL)
        .color(p.ink_tertiary)
        .truncate_fade()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .child(
      el()
        .size(20.0, 20.0)
        .center()
        .radius(radius::SM)
        .hover_fill(p.fill_hover)
        .group_opacity(0.0, 1.0)
        .label("New thread")
        .help(format!("New thread in {}", project.name))
        .child(icon(&glyph::PLUS, 12.0).color(p.ink_tertiary)),
    )
    .on_press(move |s: &mut State| s.select(Selection::Project(id)));

  col().w_full().gap(space::SPACE_0_5).child(header).children(
    s.threads(id).into_iter().map(|(thread, status)| {
      thread_row(s, theme, "thread", thread, status, now)
    }),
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

fn search(theme: &Theme) -> El {
  let p = theme.palette;

  row()
    .key("search-row")
    .w_full()
    .h(32.0)
    .mb(space::SPACE_1)
    .px(space::SPACE_2)
    .gap(space::SPACE_2)
    .center_y()
    .radius(radius::MD)
    .fill(p.fill_hover)
    .child(icon(&glyph::SEARCH, 14.0).color(p.ink_tertiary))
    .child(
      text("Search or jump")
        .font(typography::UI)
        .color(p.ink_tertiary)
        .grow(1.0),
    )
    .child(keycap::keycap(theme, &["⌘", "K"]))
    .on_press(|s: &mut State, tx: &mut Tx| {
      s.palette = Visibility::Shown;
      s.choice = 0;
      s.query = TextEdit::default();
      tx.focus_when_shown("palette-input", false);
    })
}

pub(crate) fn sidebar(s: &State, theme: &Theme, inset: f32, now: i64) -> El {
  let p = theme.palette;

  let projects = s.projects();

  let list = col()
    .key("projects")
    .w_full()
    .px(space::SPACE_2)
    .pt(space::SPACE_2)
    .pb(space::SPACE_4)
    .child(search(theme))
    .child(now_row(s, theme))
    .child(el().h(space::SPACE_5))
    .children(
      projects
        .iter()
        .enumerate()
        .map(|(i, id)| project(s, theme, *id, i == 0, now)),
    );

  col()
    .key("sidebar")
    .w(WIDTH)
    .h_full()
    .min_h(0.0)
    .fill(p.bg_sidebar)
    .child(
      row()
        .key("sidebar-titlebar")
        .w_full()
        .h(header::HEIGHT)
        .pl(inset.max(space::SPACE_4))
        .pr(space::SPACE_2)
        .gap(space::SPACE_0_5)
        .center_y()
        .window_drag()
        .child(el().grow(1.0))
        .children(s.project().map(|project| {
          icon_button::icon_button(
            theme,
            "new-thread",
            &glyph::COMPOSE,
            28.0,
            "New thread  ⌘N",
          )
          .on_press(move |s: &mut State| {
            s.select(Selection::Project(project));
          })
        }))
        .child(
          icon_button::icon_button(
            theme,
            "hide-sidebar",
            &glyph::SIDEBAR,
            28.0,
            "Hide sidebar  ⌘B",
          )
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
    .child(path(s, theme))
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

  let (font, ink) = match (selected, status) {
    (true, _) => (typography::UI_STRONG, p.ink_strong),
    (false, Status::NeedsYou | Status::Unread) => {
      (typography::UI_STRONG, p.ink)
    }
    (false, _) => (typography::UI, p.ink_secondary),
  };

  let meta = match status {
    Status::NeedsYou => s
      .pending(id)
      .and_then(|(approval, _)| s.asked.get(&approval))
      .map(|asked| (Elapsed::between(*asked, now).clock(), p.ink_strong)),
    Status::Working => s
      .running(id)
      .and_then(|run| s.timings.get(&run))
      .map(|timing| (timing.elapsed(now).clock(), p.ink_secondary)),
    _ => None,
  };

  row()
    .key(format!("{prefix}-{id}"))
    .w_full()
    .h(30.0)
    .pl(space::SPACE_2 + INDENT * f32::from(depth))
    .pr(space::SPACE_2)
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
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(status_glyph::status_glyph(theme, status))
    .child(
      text(thread.title.clone())
        .font(font)
        .color(ink)
        .truncate_fade()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .children(
      meta
        .map(|(meta, color)| text(meta).font(typography::MONO_SM).color(color)),
    )
    .on_press(move |s: &mut State| s.select(Selection::Thread(id)))
}

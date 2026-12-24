use super::*;

pub(crate) const HEIGHT: f32 = 52.0;

pub(crate) fn header(
  s: &State,
  theme: &Theme,
  inset: f32,
  narrow: bool,
  docked: bool,
) -> El {
  let p = theme.palette;

  let (project, thread) = match s.selection {
    Selection::Thread(thread) => (
      s.model.threads().get(&thread).map(|thread| thread.project),
      Some(thread),
    ),
    Selection::None | Selection::Project(_) => (s.hero(), None),
    Selection::Automations | Selection::Inbox => (None, None),
  };

  let mut crumb = row()
    .key("crumb")
    .gap(space::SPACE_1_5)
    .center_y()
    .grow(1.0)
    .shrink()
    .min_w(0.0)
    .mx(-space::SPACE_1)
    .px(space::SPACE_1)
    .clip_x();

  if narrow || s.preferences.sidebar == Visibility::Hidden {
    crumb = crumb.child(
      icon_button::icon_button(
        theme,
        "show-sidebar",
        &glyph::SIDEBAR,
        28.0,
        &s.keymap.help(Action::ToggleSidebar, "Show sidebar"),
      )
      .radius(radius::SM)
      .mr(space::SPACE_1)
      .on_press(|s: &mut State| s.toggle_sidebar()),
    );
  }

  if let Some(project) = project.and_then(|id| s.model.projects().get(&id)) {
    crumb = crumb.child(sidebar::badge(theme, Some(project)));

    crumb = if thread.is_some() {
      crumb
        .child(
          text(project.name.clone())
            .font(typography::ROW_STRONG)
            .color(p.ink_secondary),
        )
        .child(
          text("/")
            .font(typography::ROW_STRONG)
            .color(p.ink_secondary)
            .mx(space::SPACE_1_5),
        )
    } else {
      crumb.child(
        text(project.name.clone())
          .font(typography::ROW_STRONG)
          .color(p.ink),
      )
    };
  }

  let mut chips = row().key("chips").gap(space::SPACE_1).center_y();

  if s.selection == Selection::Inbox {
    crumb = crumb.child(text("Inbox").font(typography::UI_STRONG).color(p.ink));

    let board = s.board(s.clock.now());

    let count =
      |lane: Lane| board.iter().filter(|(other, ..)| *other == lane).count();

    let parts = [
      (count(Lane::Working), "working"),
      (count(Lane::NeedsYou), "waiting"),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .enumerate()
    .flat_map(|(index, (count, word))| {
      (index > 0)
        .then(|| text(" · ").font(typography::CAPTION).color(p.ink_tertiary))
        .into_iter()
        .chain([
          text(count.to_string())
            .font(typography::MONO_SM)
            .color(p.ink_secondary),
          text(format!(" {word}"))
            .font(typography::CAPTION)
            .color(p.ink_secondary),
        ])
    })
    .collect::<Vec<El>>();

    chips = chips.child(row().key("inbox-summary").center_y().children(parts));
  }

  if s.selection == Selection::Automations {
    crumb =
      crumb.child(text("Scheduled").font(typography::UI_STRONG).color(p.ink));
  }

  if let Some(id) = thread
    && let Some(thread) = s.model.threads().get(&id)
  {
    crumb = if let Some(title) = s.renaming(id, Place::Header) {
      crumb.child(
        thread_menu::title(theme, title, typography::ROW_STRONG).grow(1.0),
      )
    } else {
      crumb.child(
        row()
          .key("crumb-title")
          .gap(space::SPACE_1)
          .center_y()
          .shrink()
          .min_w(0.0)
          .radius(radius::XS)
          .hover_group()
          .label(format!("Thread actions for {}", thread.title))
          .child(
            el()
              .key(format!("crumb-title/{id}"))
              .transition(Transition::none())
              .shrink()
              .min_w(0.0)
              .child(
                text(line::flatten(&thread.title))
                  .key(format!("crumb-title/{id}/{}", thread.title))
                  .font(typography::ROW_STRONG)
                  .color(p.ink)
                  .truncate_fade()
                  .shrink()
                  .min_w(0.0),
              ),
          )
          .child(
            icon(&glyph::CHEVRON_DOWN, 14.0)
              .color(p.ink_tertiary)
              .group_opacity(0.0, 1.0),
          )
          .on_press(move |s: &mut State, tx: &mut Tx| {
            thread_menu::open(s, id, Place::Header, "crumb-title", tx);
          }),
      )
    };

    if let Some(parent) = thread.parent.filter(|_| thread.side_chat())
      && let Some(source) = s.model.threads().get(&parent)
    {
      chips = chips.child(
        Button::new("open-parent", "Open parent thread")
          .size(ButtonSize::Sm)
          .variant(ButtonVariant::Quiet)
          .build(theme)
          .help(source.title.clone())
          .on_press(move |s: &mut State| s.select(Selection::Thread(parent))),
      );
    }

    if !docked {
      chips = chips.child(toggles(s, theme, narrow));
    }
  }

  let mut bar = row()
    .key("titlebar")
    .w_full()
    .h(HEIGHT)
    .pl(if narrow {
      inset + space::SPACE_2
    } else {
      (inset + space::SPACE_2).max(space::SPACE_5)
    })
    .pr(space::SPACE_3)
    .gap(space::SPACE_3)
    .center_y()
    .window_drag()
    .child(crumb)
    .child(chips);

  if thread.is_some() {
    bar = bar.child(
      hairline(p.line)
        .key("titlebar-rule")
        .pin(Some(0.0), None, Some(0.0), Some(0.0))
        .live_opacity(s.scrolled.smooth_with(motion::CSS_ENTER)),
    );
  }

  bar
}

pub(crate) fn terminal_toggle(s: &State, theme: &Theme) -> El {
  icon_button::icon_button(
    theme,
    "toggle-terminal",
    &glyph::PANEL_BOTTOM,
    28.0,
    &s.keymap
      .help(Action::ToggleTerminal, "Toggle terminal drawer"),
  )
  .fill(if s.drawer().is_some() {
    theme.palette.fill_hover
  } else {
    Color::TRANSPARENT
  })
  .on_press(|s: &mut State, tx: &mut Tx| {
    Action::ToggleTerminal.perform(s.thread(), s, tx);
  })
}

pub(crate) fn toggles(s: &State, theme: &Theme, narrow: bool) -> El {
  let toggle = |key: &str, glyph: &'static Icon, help: &str, on: bool| {
    icon_button::icon_button(theme, key, glyph, 28.0, help).fill(if on {
      theme.palette.fill_hover
    } else {
      Color::TRANSPARENT
    })
  };

  let details = (!narrow).then(|| {
    let blocked = Action::ToggleDetails.blocked(s);

    let button = toggle(
      "toggle-details",
      &glyph::DETAILS,
      blocked.unwrap_or("Toggle thread details"),
      s.details_shown(),
    );

    if blocked.is_some() {
      return button.opacity(0.4).disabled(true);
    }

    button.on_press(State::toggle_details)
  });

  let toggles = row().gap(space::SPACE_1).center_y().children(details);

  if s.inspecting() {
    return toggles;
  }

  toggles.child(terminal_toggle(s, theme)).child(
    toggle("toggle-panel", &glyph::PANEL, "Toggle right panel", false)
      .on_press(|s: &mut State| s.inspect()),
  )
}

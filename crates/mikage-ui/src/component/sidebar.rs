use super::*;

const BADGE: f32 = 14.0;

const ICON: f32 = 16.0;

const INDENT: f32 = 12.0;

pub(crate) const COLLAPSE: f32 = 0.25;

pub(crate) const MIN_WIDTH: f32 = 208.0;

pub(crate) const NARROW: f32 = 768.0;

const PEEK: f32 = 12.0;

pub(crate) const ROOM: f32 = 640.0;

pub(crate) const WIDTH: f32 = 256.0;

pub(crate) fn badge(theme: &Theme, project: Option<&Project>) -> El {
  let p = theme.palette;

  if project.is_some_and(|project| project.scratch) {
    return icon(&glyph::FOLDER_DASHED, BADGE).color(p.ink_tertiary);
  }

  let initial = project
    .map_or("", |project| project.name.as_str())
    .chars()
    .next()
    .map_or_else(String::new, |initial| initial.to_uppercase().to_string());

  el()
    .size(BADGE, BADGE)
    .center()
    .radius(3.5)
    .fill(p.fill_selected)
    .child(
      text(initial)
        .font(TextStyle::new(8.5, 700.0).lh(10.0))
        .color(p.ink_secondary),
    )
}

fn compact_row(
  s: &State,
  theme: &Theme,
  id: ThreadId,
  status: Status,
  now: i64,
  chip: bool,
) -> El {
  let p = theme.palette;

  let thread = &s.model.threads()[&id];

  let selected = s.selection == Selection::Thread(id);

  let shelved = Shelf::of(thread) != Some(Shelf::Active);

  let snoozed = thread.snoozed().is_some()
    && !matches!(status, Status::NeedsYou | Status::Working);

  let (font, color) = if selected {
    (typography::ROW_STRONG, p.ink_strong)
  } else if shelved {
    (typography::ROW, p.ink_tertiary)
  } else if matches!(
    status,
    Status::Failed | Status::NeedsYou | Status::Stopped | Status::Unread
  ) {
    (typography::ROW_STRONG, p.ink)
  } else {
    (typography::ROW, p.ink_secondary)
  };

  let title = if let Some(title) = s.renaming(id, Place::Sidebar) {
    thread_menu::title(theme, title, font)
  } else {
    text(line::flatten(&thread.title))
      .key(format!("thread-{id}/title/{}", thread.title))
      .font(font)
      .color(color)
      .truncate()
  };

  let open = thread.is_open();

  let trailing = row()
    .h(20.0)
    .gap(space::SPACE_1_5)
    .center_y()
    .children(
      (status != Status::Idle && !snoozed)
        .then(|| status_glyph::status_glyph(theme, status)),
    )
    .child(meta(s, theme, id, status, now));

  let leading = chip.then(|| {
    let badge = badge(theme, s.model.projects().get(&thread.project));

    let slot = el().size(ICON, ICON).center();

    if thread.pinned() {
      slot
        .key(format!("unpin-{id}"))
        .label("Unpin thread")
        .help("Unpin thread")
        .child(badge.group_opacity(1.0, 0.0))
        .child(
          icon(&glyph::PIN_OFF, 12.0)
            .color(p.ink_secondary)
            .group_opacity(0.0, 1.0)
            .pin(Some(2.0), Some(2.0), None, None),
        )
        .on_press(move |s: &mut State| s.pin(id))
    } else {
      slot.child(badge)
    }
  });

  interact(
    row()
      .key(format!("thread-{id}"))
      .w_full()
      .h(36.0)
      .pl(if chip {
        space::SPACE_2_5
      } else {
        space::SPACE_2_5 + ICON + space::SPACE_2_5
      })
      .pr(space::SPACE_2_5)
      .gap(space::SPACE_2_5)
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
      .hover_group()
      .children(leading)
      .child(title.grow(1.0).shrink().min_w(0.0))
      .child(if open {
        swap(trailing, actions(theme, id, thread))
      } else {
        swap(trailing, unsettle(theme, id))
      }),
    id,
  )
}

fn count(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let board = s.board(unix_ms());

  let waiting = board
    .iter()
    .filter(|(lane, ..)| *lane == Lane::NeedsYou)
    .count();

  let working = board
    .iter()
    .filter(|(lane, ..)| *lane == Lane::Working)
    .count();

  if waiting > 0 {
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
  }
}

fn footer(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let connected = s.mode == Mode::Scene || s.connection.remote().is_some();

  let dot = el().size(6.0, 6.0).radius(radius::FULL);

  let (dot, word) = match s.connection {
    _ if connected => (dot.fill(p.signal_connected), "Connected"),
    Connection::Offline => (dot.fill(p.danger), "Offline"),
    Connection::Unreachable => (dot.fill(p.danger), "Not connected"),
    Connection::Booting(_) | Connection::Live(_) | Connection::Pending => (
      dot.fill(p.signal_connecting).looping(LoopSpec::opacity(
        motion::BREATHE_PERIOD,
        0.0,
        motion::BREATHE_LOW,
        1.0,
      )),
      "Connecting…",
    ),
  };

  col().w_full().px(space::SPACE_2).pb(space::SPACE_2).child(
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
        .on_press(|s: &mut State| {
          s.modal = Some(Modal::Settings(Pane::General));
        }),
      )
      .child(
        icon_button::icon_button(
          theme,
          "usage",
          &glyph::CHART,
          28.0,
          &Action::OpenUsage.help("Usage"),
        )
        .size(32.0, 32.0)
        .radius(radius::MD)
        .on_press(|s: &mut State| {
          s.modal = Some(Modal::Usage(UsageView::default()));
        }),
      )
      .child(el().grow(1.0))
      .children(triage::undo(s, theme, unix_ms()))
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

fn interact(row: El, id: ThreadId) -> El {
  row
    .on_press(move |s: &mut State| s.select(Selection::Thread(id)))
    .on_double_press(move |s: &mut State, tx: &mut Tx| {
      s.rename(id, Place::Sidebar, tx);
    })
    .on_secondary_press(move |s: &mut State, press, tx| {
      thread_menu::open(s, id, Place::Sidebar, press, tx);
    })
}

fn meta(
  s: &State,
  theme: &Theme,
  id: ThreadId,
  status: Status,
  now: i64,
) -> El {
  let p = theme.palette;

  if let Some(until) = s.model.threads().get(&id).and_then(Thread::snoozed)
    && !matches!(status, Status::NeedsYou | Status::Working)
  {
    return row()
      .gap(space::SPACE_1)
      .center_y()
      .child(icon(&glyph::CLOCK, 12.0).color(p.ink_tertiary))
      .child(
        text(SnoozeChoice::remaining(until, now))
          .font(typography::CAPTION)
          .color(p.ink_tertiary),
      );
  }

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

  if matches!(status, Status::NeedsYou | Status::Working) {
    text(meta).font(typography::MONO_SM).color(color)
  } else {
    text(meta).font(typography::CAPTION).color(color)
  }
}

fn nav(s: &State, theme: &Theme) -> El {
  col()
    .key("nav")
    .w_full()
    .px(space::SPACE_2)
    .pt(space::SPACE_2_5)
    .pb(space::SPACE_2)
    .gap(space::SPACE_0_5)
    .child(
      nav_row(
        theme,
        (
          "new-thread",
          &glyph::COMPOSE,
          "New thread",
          "New thread  ⌘N",
        ),
        matches!(s.selection, Selection::Project(_)),
        None,
      )
      .on_press(|s: &mut State, tx: &mut Tx| {
        if !Action::NewThread.perform(s.thread(), s, tx) {
          Action::NewScratchThread.perform(s.thread(), s, tx);
        }
      }),
    )
    .child(
      nav_row(
        theme,
        ("inbox", &glyph::INBOX, "Inbox", "Inbox  ⌘0"),
        s.selection == Selection::Inbox,
        count(s, theme),
      )
      .on_press(|s: &mut State| s.select(Selection::Inbox)),
    )
    .child(
      nav_row(
        theme,
        ("automations", &glyph::CLOCK, "Scheduled", "Scheduled"),
        s.selection == Selection::Automations,
        None,
      )
      .on_press(|s: &mut State| s.select(Selection::Automations)),
    )
}

fn nav_row(
  theme: &Theme,
  (key, glyph, label, help): (&str, &'static Icon, &str, &str),
  selected: bool,
  trailing: Option<El>,
) -> El {
  let p = theme.palette;

  row()
    .key(key)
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
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(label)
    .help(help)
    .child(icon(glyph, 16.0).color(if selected {
      p.ink_strong
    } else {
      p.ink_secondary
    }))
    .child(
      text(label)
        .font(if selected {
          typography::UI_STRONG
        } else {
          typography::UI
        })
        .color(if selected { p.ink_strong } else { p.ink })
        .grow(1.0),
    )
    .children(trailing)
}

fn project_menu(s: &State, id: ProjectId, press: PointerPress, tx: &mut Tx) {
  tx.popup_menu(
    PopupMenu::new()
      .item(PopupItem::new("new-thread", "New thread"))
      .item(PopupItem::new("path", "Copy path"))
      .separator()
      .item(
        PopupItem::new("remove", "Remove project\u{2026}")
          .destructive(true)
          .enabled(s.removable(id)),
      ),
    press,
    move |s: &mut State, picked, tx| match picked {
      Some("new-thread") => s.select(Selection::Project(id)),
      Some("path") => {
        if let Some(project) = s.model.projects().get(&id) {
          tx.copy(project.root.to_string());
        }
      }
      Some("remove") => {
        s.dialog = Some(Dialog::Confirm(Confirm::RemoveProject(id)));
      }
      _ => {}
    },
  );
}

fn project_row(
  s: &State,
  theme: &Theme,
  id: ProjectId,
  collapsed: bool,
  hidden: &[Status],
) -> El {
  let p = theme.palette;

  let project = s.model.projects().get(&id);

  let name = project.map_or("", |project| project.name.as_str());

  let help = format!("New thread in {name}");

  let count = (collapsed && !hidden.is_empty()).then(|| {
    text(hidden.len().to_string())
      .font(typography::CAPTION)
      .color(p.ink_tertiary)
      .group_opacity(1.0, 0.0)
  });

  let waiting = hidden.contains(&Status::NeedsYou).then(|| {
    el()
      .size(6.0, 6.0)
      .radius(radius::FULL)
      .fill(p.blush)
      .label("Needs you")
  });

  let chevron = icon(&glyph::CHEVRON, 12.0).color(p.ink_tertiary);

  let chevron = if collapsed {
    chevron
  } else {
    chevron.rotate(FRAC_PI_2).group_opacity(0.0, 1.0)
  };

  col().key(format!("group-{id}")).w_full().child(
    row()
      .key(format!("project-{id}"))
      .w_full()
      .h(32.0)
      .px(space::SPACE_2_5)
      .gap(space::SPACE_2_5)
      .center_y()
      .radius(radius::SM)
      .hover_fill(p.fill_hover)
      .press_fill(p.fill_press)
      .hover_motion(Anim::INSTANT, Anim::INSTANT)
      .hover_group()
      .label(name)
      .help(if collapsed {
        "Show threads"
      } else {
        "Hide threads"
      })
      .child(el().size(ICON, ICON).center().child(badge(theme, project)))
      .child(
        text(name.to_owned())
          .font(typography::UI_STRONG)
          .color(p.ink)
          .truncate_fade()
          .grow(1.0)
          .shrink()
          .min_w(0.0),
      )
      .children(waiting)
      .child(
        el().min_w(20.0).h(20.0).center().children(count).child(
          el()
            .key(format!("new-thread-{id}"))
            .size(20.0, 20.0)
            .center()
            .radius(radius::SM)
            .hover_fill(p.fill_hover)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .group_opacity(0.0, 1.0)
            .label(help.clone())
            .help(help)
            .child(icon(&glyph::PLUS, 12.0).color(p.ink_secondary))
            .on_press(move |s: &mut State| s.select(Selection::Project(id)))
            .pin(None, Some(0.0), Some(0.0), None),
        ),
      )
      .child(chevron)
      .on_press(move |s: &mut State| s.fold(id))
      .on_secondary_press(move |s: &mut State, press, tx| {
        project_menu(s, id, press, tx);
      }),
  )
}

fn action(
  theme: &Theme,
  key: String,
  (glyph, size): (&'static Icon, f32),
  help: &str,
) -> El {
  let p = theme.palette;

  el()
    .key(key)
    .size(20.0, 20.0)
    .center()
    .radius(radius::SM)
    .hover_fill(p.fill_hover)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(help)
    .help(help)
    .child(icon(glyph, size).color(p.ink_secondary))
}

fn actions(theme: &Theme, id: ThreadId, thread: &Thread) -> El {
  let anchor = format!("snooze-{id}");

  let snooze = if thread.snoozed().is_some() {
    action(
      theme,
      format!("wake-{id}"),
      (&glyph::SUN, 12.0),
      "Wake thread now",
    )
    .on_press(move |s: &mut State| s.snooze(id, None))
  } else {
    action(
      theme,
      anchor.clone(),
      (&glyph::CLOCK, 12.0),
      "Snooze thread",
    )
    .on_press(move |_: &mut State, tx: &mut Tx| {
      tx.popup_menu(
        triage::snooze_menu(unix_ms()),
        &anchor,
        move |s: &mut State, picked, _| {
          if let Some(until) = picked.and_then(triage::snooze) {
            s.snooze(id, Some(until));
          }
        },
      );
    })
  };

  let settle = if thread.uncommitted {
    "Settle thread (keeps uncommitted changes)"
  } else {
    "Settle thread"
  };

  row()
    .h(20.0)
    .center_y()
    .group_opacity(0.0, 1.0)
    .child(snooze)
    .child(
      action(theme, format!("settle-{id}"), (&glyph::CHECK, 14.0), settle)
        .on_press(move |s: &mut State| s.close(id)),
    )
}

fn scope(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let scoped = s.scoped();

  let project = scoped.and_then(|id| s.model.projects().get(&id));

  let help = project.map_or_else(
    || "All projects".to_owned(),
    |project| format!("Projects: {}", project.name),
  );

  let menu = s
    .projects_by_name()
    .into_iter()
    .fold(
      PopupMenu::new()
        .item(PopupItem::new("all", "All projects").checked(scoped.is_none()))
        .separator(),
      |menu, id| {
        menu.item(
          PopupItem::new(id.to_string(), s.model.projects()[&id].name.clone())
            .checked(scoped == Some(id)),
        )
      },
    )
    .separator()
    .item(PopupItem::new("add", "Add project\u{2026}"));

  el()
    .key("project-scope")
    .size(28.0, 28.0)
    .center()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(help.clone())
    .help(help)
    .child(match project {
      Some(project) => badge(theme, Some(project)),
      None => icon(&glyph::FILTER, ICON).color(p.ink_tertiary),
    })
    .on_press(move |_: &mut State, tx: &mut Tx| {
      tx.popup_menu(
        menu.clone(),
        "project-scope",
        |s: &mut State, picked, tx| match picked {
          Some("add") => State::browse(tx),
          Some("all") => s.scope_sidebar(None),
          Some(picked) => {
            if let Ok(project) = picked.parse::<ProjectId>() {
              s.scope_sidebar(Some(project));
            }
          }
          None => {}
        },
      );
    })
}

fn scoped_empty(s: &State, theme: &Theme, project: ProjectId) -> El {
  let p = theme.palette;

  let name = s
    .model
    .projects()
    .get(&project)
    .map_or("", |project| project.name.as_str());

  let message = if s.model.threads_of(project).next().is_some() {
    format!("No active threads in {name}")
  } else {
    format!("No threads in {name} yet")
  };

  col()
    .key("scope-empty")
    .w_full()
    .px(space::SPACE_2_5)
    .py(space::SPACE_4)
    .gap(space::SPACE_2)
    .child(
      text(message)
        .font(typography::CAPTION)
        .color(p.ink_tertiary)
        .wrap()
        .w_full(),
    )
    .child(
      Button::new("show-all-projects", "Show all projects")
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .build(theme)
        .on_press(|s: &mut State| s.scope_sidebar(None)),
    )
}

fn shelf(
  theme: &Theme,
  key: &str,
  name: &str,
  count: usize,
  shown: Visibility,
) -> El {
  let p = theme.palette;

  let chevron = icon(&glyph::CHEVRON, 12.0).color(p.ink_tertiary);

  row()
    .key(key)
    .w_full()
    .h(32.0)
    .px(space::SPACE_2_5)
    .gap(space::SPACE_1_5)
    .center_y()
    .radius(radius::SM)
    .hover_fill(p.fill_hover)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .child(
      text(name.to_owned())
        .font(typography::LABEL)
        .color(p.ink_secondary)
        .grow(1.0),
    )
    .child(
      text(count.to_string())
        .font(typography::CAPTION)
        .color(p.ink_secondary),
    )
    .child(if shown == Visibility::Shown {
      chevron.rotate(FRAC_PI_2)
    } else {
      chevron
    })
}

pub(crate) fn sheet(
  s: &State,
  theme: &Theme,
  now: i64,
  window: f32,
) -> [El; 2] {
  [
    el()
      .key("sidebar-scrim")
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .fill(theme.palette.scrim)
      .on_press(|s: &mut State| s.sheet = Visibility::Hidden),
    sidebar(s, theme, 0.0, now, window - PEEK)
      .pin(Some(0.0), Some(0.0), None, Some(0.0))
      .elevate(&shadow::pop(theme.dark))
      .transition(
        Transition::move_edge(Edge::Leading)
          .springs(motion::pair::GLIDE)
          .fade_last(0.01),
      ),
  ]
}

pub(crate) fn sidebar(
  s: &State,
  theme: &Theme,
  inset: f32,
  now: i64,
  width: f32,
) -> El {
  let p = theme.palette;

  let list = col()
    .key("threads")
    .w_full()
    .px(space::SPACE_2)
    .pt(space::SPACE_2)
    .pb(space::SPACE_4)
    .gap(space::SPACE_0_5)
    .children(s.rows().into_iter().enumerate().scan(
      false,
      |grouped, (index, row)| {
        Some(match row {
          Row::Project {
            collapsed,
            hidden,
            id,
          } => {
            *grouped = true;
            project_row(s, theme, id, collapsed, &hidden).pt(if index > 0 {
              space::SPACE_2
            } else {
              0.0
            })
          }
          Row::Thread(thread, status) => {
            if s.preferences.grouping == Grouping::Flat {
              thread_row(s, theme, "thread", thread, status, now)
            } else {
              compact_row(s, theme, thread, status, now, !*grouped)
            }
          }
        })
      },
    ));

  let snoozed = s.recent(Shelf::Snoozed);

  let settled = s.recent(Shelf::Settled);

  let empty = s
    .scoped()
    .filter(|_| s.rows().is_empty())
    .map(|project| scoped_empty(s, theme, project));

  let list = list
    .children(empty)
    .child(el().grow(1.0))
    .children((!snoozed.is_empty()).then(|| {
      shelf(theme, "snoozed", "Snoozed", snoozed.len(), s.snoozed)
        .on_press(|s: &mut State| s.snoozed = s.snoozed.toggle())
    }))
    .children(
      (s.snoozed == Visibility::Shown)
        .then_some(snoozed)
        .into_iter()
        .flatten()
        .map(|(thread, status)| {
          compact_row(s, theme, thread, status, now, true)
        }),
    )
    .children((!settled.is_empty()).then(|| {
      shelf(theme, "settled", "Settled", settled.len(), s.settled)
        .on_press(|s: &mut State| s.settled = s.settled.toggle())
    }))
    .children(
      (s.settled == Visibility::Shown)
        .then_some(settled)
        .into_iter()
        .flatten()
        .map(|(thread, status)| {
          compact_row(s, theme, thread, status, now, true)
        }),
    );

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
        .child(
          text("mikage")
            .font(typography::ROW_STRONG)
            .color(p.ink_secondary)
            .grow(1.0),
        )
        .child(scope(s, theme))
        .child(
          icon_button::icon_button(
            theme,
            "search",
            &glyph::SEARCH,
            28.0,
            "Search  ⌘K",
          )
          .radius(radius::MD)
          .on_press(|s: &mut State, tx: &mut Tx| s.open_palette(None, tx)),
        )
        .child(
          icon_button::icon_button(
            theme,
            "hide-sidebar",
            &glyph::SIDEBAR,
            28.0,
            &Action::ToggleSidebar.help("Hide sidebar"),
          )
          .radius(radius::MD)
          .on_press(|s: &mut State| s.toggle_sidebar()),
        ),
    )
    .child(nav(s, theme))
    .child(
      list
        .scroll(ScrollSpec::default())
        .grow(1.0)
        .shrink()
        .min_h(0.0),
    )
    .child(footer(s, theme))
}

fn swap(rest: El, actions: El) -> El {
  el()
    .equal_columns(1)
    .mr(-4.0)
    .child(
      row()
        .grid_cell(0)
        .pr(4.0)
        .justify_end()
        .center_y()
        .group_opacity(1.0, 0.0)
        .child(rest),
    )
    .child(row().grid_cell(0).justify_end().center_y().child(actions))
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

  let project = s.model.projects().get(&thread.project);

  let name = project.map_or("", |project| project.name.as_str());

  let open = thread.is_open();

  let meta = meta(s, theme, id, status, now);

  let pin = thread.pinned().then(|| {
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

  let title = if let Some(title) = s.renaming(id, Place::Sidebar) {
    thread_menu::title(theme, title, typography::ROW_STRONG)
  } else {
    text(line::flatten(&thread.title))
      .key(format!("{prefix}-{id}/title/{}", thread.title))
      .font(typography::ROW_STRONG)
      .color(if selected { p.ink_strong } else { p.ink })
      .truncate()
  };

  let word = match status {
    Status::Idle if thread.harness.is_none() => "New",
    status => status.word(),
  };

  interact(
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
            text(name.to_owned())
              .font(typography::CAPTION)
              .color(p.ink_secondary)
              .truncate()
              .grow(1.0)
              .shrink()
              .min_w(0.0),
          )
          .child(if open {
            swap(meta, actions(theme, id, thread))
          } else {
            swap(meta, unsettle(theme, id))
          }),
      )
      .child(title.w_full())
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
              .font(typography::CAPTION)
              .color(p.ink_secondary)
              .truncate()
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
      ),
    id,
  )
}

fn unsettle(theme: &Theme, id: ThreadId) -> El {
  action(
    theme,
    format!("unsettle-{id}"),
    (&glyph::UNDO, 14.0),
    "Un-settle thread",
  )
  .group_opacity(0.0, 1.0)
  .on_press(move |s: &mut State| s.reopen(id))
}

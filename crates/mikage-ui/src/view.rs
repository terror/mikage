use super::*;

#[cfg(test)]
mod tests;

fn body(s: &State, theme: &Theme, now: i64, [window, height]: [f32; 2]) -> El {
  if s.selection == Selection::Automations {
    return automations::automations(s, theme);
  }

  if s.selection == Selection::Inbox {
    return inbox::inbox(s, theme, now);
  }

  if let Selection::Thread(thread) = s.selection {
    let room = s.room(window);

    let gutter = if window < sidebar::NARROW
      || room - space::SPACE_6 * 2.0 < composer::narrowest(s)
    {
      space::SPACE_3
    } else {
      space::SPACE_6
    };

    let width = (room - gutter * 2.0).min(composer::WIDTH);

    let drawer = s
      .drawer()
      .map(|drawer| terminals::drawer(s, theme, drawer, height));

    return col()
      .key("body")
      .w_full()
      .flex_h()
      .child(
        col()
          .key("reader")
          .w_full()
          .flex_h()
          .child(transcript::transcript(s, theme, thread, now))
          .children(component::minimap::minimap(s, theme)),
      )
      .child(
        col()
          .key("composer-dock")
          .w_full()
          .px(gutter)
          .pb(space::SPACE_4)
          .items_center()
          .child(
            el()
              .w_full()
              .max_w(composer::WIDTH)
              .children(s.behind.then(|| transcript::jump(theme)))
              .child(composer::composer(s, theme, now, width)),
          ),
      )
      .children(drawer)
      .children(finder::finder(s, theme, Searched::Thread).map(|bar| {
        bar.pin(None, Some(space::SPACE_3), Some(space::SPACE_3), None)
      }));
  }

  match s.hero() {
    Some(project) => empty_state::hero(s, theme, project, now),
    None => component::welcome::welcome(s, theme),
  }
}

fn divider(
  theme: &Theme,
  key: &str,
  on_drag: impl Fn(&mut State, &mut Drag, &mut Tx) + 'static,
) -> El {
  el()
    .w(1.0)
    .h_full()
    .fill(theme.palette.line)
    .paint_order(1)
    .child(
      el()
        .key(key.to_owned())
        .w(9.0)
        .h_full()
        .pin(Some(-4.0), Some(0.0), None, Some(0.0))
        .center()
        .cursor(Cursor::ResizeColumn)
        .hover_group()
        .child(
          el()
            .w(2.0)
            .h_full()
            .fill(theme.palette.line_strong)
            .group_opacity(0.0, 1.0),
        )
        .on_drag(on_drag),
    )
}

fn main(
  s: &State,
  theme: &Theme,
  now: i64,
  size: [f32; 2],
  inset: f32,
  narrow: bool,
  docked: bool,
) -> El {
  col()
    .key("main")
    .flex_w()
    .h_full()
    .min_h(0.0)
    .fill(theme.palette.bg_page)
    .child(header::header(s, theme, inset, narrow, docked))
    .children(
      (!matches!(s.overlays.modal(), Some(Modal::Settings(_))))
        .then(|| banner::banner(s, theme))
        .flatten(),
    )
    .child(body(s, theme, now, size))
}

fn overlays(s: &State, theme: &Theme, cx: &Cx<State>, shell: El) -> El {
  let [top, right, bottom, left] = cx.safe_area();

  let band = if cx.titlebar_inset() > 0.0 {
    header::HEIGHT
  } else {
    0.0
  };

  let root = el()
    .w_full()
    .h_full()
    .pt(top)
    .pr(right)
    .pb(bottom)
    .pl(left)
    .fill(theme.palette.bg_page)
    .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
    .overlay_target("overlay")
    .on_layout(|s: &mut State, [_, _, width, _]: [f32; 4]| {
      s.frame = s.frame.fit(width);
    })
    .child(shell)
    .children(component::modal::shown(
      s,
      theme,
      [cx.window_width(), cx.window_height()],
      band,
      cx.unix_ms(),
    ))
    .children(palette::palette(
      s,
      theme,
      cx.window_width(),
      cx.window_height(),
    ))
    .children(component::dialog::dialog(
      s,
      theme,
      [cx.window_width(), cx.window_height()],
    ))
    .children(transcript::cite(s, theme, cx))
    .on_window_focus(|s: &mut State, focused, _| s.focus(focused))
    .on_paste_content(paste);

  if cfg!(target_arch = "wasm32") {
    root
  } else {
    root.on_drop_files(|s: &mut State, paths, _| s.drop_folders(paths))
  }
}

fn paste(s: &mut State, content: &ClipboardContent, tx: &mut Tx) {
  if s.paste(content) {
    tx.focus("composer", false);
  }
}

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
  cx.zoom(s.preferences.text_size.zoom());

  cx.set_titlebar(s.preferences.text_size.titlebar());

  let theme = Theme::from_cx(cx, s);

  cx.press_cursor(Cursor::Pointer);

  let now = cx.unix_ms();

  if let Connection::Booting(boot) = s.connection {
    let shown = now >= s.launched + loading::DELAY;

    if !shown {
      cx.wake_at_unix(s.launched + loading::DELAY);
    }

    return loading::loading(&theme, boot, shown);
  }

  if !s.offline()
    && let Some(tick) = s.tick(now)
  {
    cx.wake_at_unix(tick);
  }

  let inset = cx.titlebar_inset();

  let inspected = s.thread().filter(|_| s.inspecting());

  let window = cx.window_width();

  let narrow = window < sidebar::NARROW;

  let width = s.fit_sidebar(window);

  let panel = if narrow {
    (window - inspector::PEEK.max(inset + space::SPACE_2)).max(0.0)
  } else {
    s.fit_inspector(window)
  };

  let shell = row().w_full().h_full().fill(theme.palette.bg_page);

  let (shell, inset) = if narrow || s.preferences.sidebar == Visibility::Hidden
  {
    (shell, inset)
  } else {
    (
      shell
        .child(sidebar::sidebar(s, &theme, inset, now, width))
        .child(divider(
          &theme,
          "sidebar-resize",
          move |s: &mut State, drag: &mut Drag, _: &mut Tx| {
            if drag.phase == Phase::Down {
              drag.data = width;
              s.resizing = Some(Divider::Sidebar);
            }

            if drag.clicks == 2 {
              s.preferences.sidebar_width = sidebar::WIDTH;
            } else {
              s.resize_sidebar(drag.data + drag.dx, window);
            }

            if drag.phase == Phase::Up {
              s.resizing = None;
            }
          },
        )),
      0.0,
    )
  };

  if let Some(thread) = inspected.filter(|_| s.diff.maximized) {
    let shell =
      shell.child(inspector::inspector(s, &theme, thread, inset, panel, now));

    return overlays(s, &theme, cx, shell);
  }

  let beside = match s.side_chat() {
    Some(side) => Some(side_chat::side_chat(s, &theme, side, panel, now)),
    None => inspected
      .map(|thread| inspector::inspector(s, &theme, thread, 0.0, panel, now)),
  };

  let (docked, sheet) = if narrow {
    (None, beside)
  } else {
    (beside, None)
  };

  let details = s
    .thread()
    .filter(|_| s.detailed(s.frame.fit(window)))
    .and_then(|id| Some((id, s.model.threads().get(&id)?)));

  let shell = shell
    .child(main(
      s,
      &theme,
      now,
      [window, cx.window_height()],
      inset,
      narrow,
      details.is_some(),
    ))
    .children(details.into_iter().flat_map(|(id, thread)| {
      [
        el().w(1.0).h_full().fill(theme.palette.line),
        details::details(s, &theme, id, thread),
      ]
    }));

  let shell = match docked {
    Some(docked) => shell
      .child(divider(
        &theme,
        "inspector-resize",
        move |s: &mut State, drag: &mut Drag, _: &mut Tx| {
          if drag.phase == Phase::Down {
            drag.data = panel;
            s.resizing = Some(Divider::Inspector);
          }

          s.resize_inspector(drag.data - drag.dx, window);

          if drag.phase == Phase::Up {
            s.resizing = None;
          }
        },
      ))
      .child(docked),
    None => shell,
  };

  let shell = if narrow {
    el()
      .w_full()
      .h_full()
      .child(shell)
      .children(sheet.into_iter().flat_map(|sheet| {
        [
          el()
            .key("inspector-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(theme.palette.scrim)
            .cursor(Cursor::Default)
            .on_press(|s: &mut State| s.close_panel()),
          sheet
            .pin(None, Some(0.0), Some(0.0), Some(0.0))
            .elevate(&shadow::pop(theme.palette))
            .transition(
              Transition::move_edge(Edge::Trailing)
                .springs(motion::pair::GLIDE)
                .fade_last(0.01),
            ),
        ]
      }))
      .children(
        (s.frame.sheet() == Visibility::Shown)
          .then(|| sidebar::sheet(s, &theme, inset, now, window))
          .into_iter()
          .flatten(),
      )
  } else {
    shell
  };

  overlays(s, &theme, cx, shell)
}

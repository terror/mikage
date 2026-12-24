use super::*;

#[cfg(test)]
mod tests;

fn body(s: &State, theme: &Theme, now: i64, height: f32, narrow: bool) -> El {
  if s.selection == Selection::Automations {
    return automations::automations(s, theme);
  }

  if s.selection == Selection::Inbox {
    return inbox::inbox(s, theme, now);
  }

  if let Selection::Thread(thread) = s.selection {
    let gutter = if narrow {
      space::SPACE_3
    } else {
      space::SPACE_6
    };

    let drawer = s
      .drawer()
      .map(|drawer| terminals::drawer(s, theme, drawer, height));

    return col()
      .key("body")
      .w_full()
      .grow(1.0)
      .shrink()
      .min_h(0.0)
      .child(
        col()
          .key("reader")
          .w_full()
          .grow(1.0)
          .shrink()
          .min_h(0.0)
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
              .child(composer::composer(s, theme, now)),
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

fn chord(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  let Some(chord) = Chord::of(event) else {
    return false;
  };

  let action = s.keymap.action(chord);

  if s.modal.is_some()
    && action.is_none_or(|action| action.spec().area != Area::General)
  {
    return false;
  }

  if let Some(action) = action {
    let focused = (action == Action::RenameThread)
      .then(|| sidebar::focused(tx))
      .flatten();

    return action.perform(focused.or(s.thread()), s, tx);
  }

  let mods = event.mods;

  let Stroke::Command(key) = chord.key else {
    return false;
  };

  match (key, mods.alt, mods.shift) {
    (digit @ '1'..='9', false, false) => s
      .numbered(digit.to_digit(10).unwrap() as usize - 1)
      .is_some_and(|thread| {
        s.select(Selection::Thread(thread));
        true
      }),
    ('g', false, shift) if mods.cmd && s.find().is_some() => {
      s.seek(!shift, tx);
      true
    }
    ('v', false, true) if !cfg!(target_arch = "wasm32") => paste_inline(s, tx),
    ('z', false, false) if !tx.text_focused() => s.undo(unix_ms()),
    _ => false,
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

fn escape(s: &mut State, now: i64, tx: &mut Tx) -> bool {
  if matches!(s.front(), Layer::Inspector | Layer::Page | Layer::Sheet)
    && s.batch.clear()
  {
    return true;
  }

  if let Some(side) = s.side_chat()
    && matches!(s.front(), Layer::Inspector | Layer::Page)
    && (s.front() == Layer::Inspector || tx.focus_within(side_chat::KEY))
  {
    return side_chat::escape(s, side, now, tx);
  }

  if matches!(s.front(), Layer::Inspector | Layer::Page) {
    if tx.focus_within(comment::BOX) {
      s.cancel_comment(tx);
      return true;
    }

    if tx.focus_within("inspector-files") && s.diff.state.selection().is_some()
    {
      return false;
    }
  }

  match s.front() {
    Layer::Dialog | Layer::Modal | Layer::Palette => return false,
    Layer::Inspector => {
      if s.find().is_some_and(|find| find.searched == Searched::Diff) {
        s.close_find(tx);
      } else if s.diff.maximized {
        s.diff.maximized = false;
      } else {
        s.preferences.inspector = Visibility::Hidden;
      }
      return true;
    }
    Layer::Page => {}
    Layer::Picker | Layer::Popover => {
      s.close_popover();
      return true;
    }
    Layer::Sheet => {
      s.frame = s.frame.put_away();
      return true;
    }
  }

  if s.find().is_some() {
    s.close_find(tx);
    return true;
  }

  if s.thread().is_some_and(|thread| s.cancel_edit(thread)) {
    return true;
  }

  if s.sendable() {
    return false;
  }

  if s.fresh() {
    s.composed_mut().fresh = false;
    return true;
  }

  if let Some((run, _)) = s.suggestion() {
    s.skipped.insert(run);
    return true;
  }

  let Some(run) = s.thread().and_then(|thread| s.running(thread)) else {
    return false;
  };

  if s.stopping(run, now) {
    return false;
  }

  s.stop(run, now);

  true
}

fn modal(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  match s.modal {
    Some(Modal::Settings(Pane::Keybindings)) if s.rebind.is_some() => {
      s.rebind_key(event)
    }
    Some(Modal::Settings(_)) if event.key == Key::Escape => {
      s.modal = None;
      true
    }
    Some(Modal::Settings(_)) => chord(s, event, tx),
    Some(Modal::Usage(_)) => usage::key(s, event, tx) || chord(s, event, tx),
    Some(Modal::Viewer(_)) => component::viewer::key(s, event),
    None => false,
  }
}

fn palette(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  if Chord::of(event).and_then(|chord| s.keymap.action(chord))
    == Some(Action::OpenPalette)
  {
    s.palette = None;
    return true;
  }

  if event.mods.alt || event.mods.shift {
    return chord(s, event, tx);
  }

  let entries = s.entries();

  let Some(palette) = &mut s.palette else {
    return false;
  };

  let query = &palette.query.text;

  if !event.mods.cmd && palette.choice.key(&event.key, query, entries.len()) {
    return true;
  }

  match (&event.key, event.mods.cmd) {
    (Key::Backspace, false) if palette.page.is_some() && query.is_empty() => {
      s.open_palette(None, tx);
      true
    }
    (Key::Escape, false) => {
      if palette.page.is_some() {
        s.open_palette(None, tx);
      } else {
        s.palette = None;
      }
      true
    }
    (Key::Enter, false) => {
      if let Some(entry) = entries.get(palette.choice.at(query, entries.len()))
      {
        s.choose(entry.clone(), tx);
      }
      true
    }
    _ => false,
  }
}

pub(crate) fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  match s.front() {
    Layer::Dialog => match (&event.key, &s.dialog) {
      (Key::Escape, _) => s.dialog.take().is_some(),
      (Key::Enter, Some(Dialog::Snooze(_))) => {
        s.snooze_until();
        true
      }
      _ => false,
    },
    Layer::Modal => modal(s, event, tx),
    Layer::Palette => palette(s, event, tx),
    front @ (Layer::Inspector
    | Layer::Page
    | Layer::Picker
    | Layer::Popover
    | Layer::Sheet) => shell(s, event, front, tx),
  }
}

fn shell(s: &mut State, event: &KeyEvent, front: Layer, tx: &mut Tx) -> bool {
  let mods = event.mods;

  if s.renaming.is_some() {
    match event.key {
      Key::Enter => {
        s.end_rename(true, tx);
        return true;
      }
      Key::Escape => {
        s.end_rename(false, tx);
        return true;
      }
      _ => {}
    }
  }

  if matches!(front, Layer::Popover | Layer::Sheet)
    && !matches!(event.key, Key::Command(_) | Key::Escape)
  {
    return false;
  }

  if tx.focus_within(terminals::KEY) && (!mods.cmd || terminals::chord(event)) {
    return false;
  }

  if event.key == Key::Enter
    && s.preferences.send_key.alternates(mods)
    && tx.text_focused()
    && tx.focus_within("composer")
    && s.thread().and_then(|thread| s.running(thread)).is_some()
  {
    s.submit(true, tx);
    return true;
  }

  if mods.alt
    && !mods.cmd
    && front == Layer::Page
    && let Some(index) = tx
      .key_base()
      .or_else(|| match &event.key {
        Key::Text(text) => text.chars().next(),
        _ => None,
      })
      .and_then(|key| key.to_digit(10))
      .and_then(|digit| usize::try_from(digit).ok()?.checked_sub(1))
    && let Some(thread) = s
      .side_chat()
      .filter(|_| tx.focus_within(side_chat::KEY))
      .or_else(|| s.attended())
    && s.pick(thread, index)
  {
    return true;
  }

  if matches!(event.key, Key::Command(_) | Key::Function(_)) {
    return chord(s, event, tx);
  }

  if event.key == Key::Up
    && mods.alt
    && !mods.cmd
    && !mods.shift
    && tx.text_focused()
    && tx.focus_within("composer")
    && s.edit_last_queued()
  {
    tx.focus("composer", false);
    return true;
  }

  if mods == Mods::SHIFT
    && matches!(event.key, Key::Down | Key::Up)
    && let Some(focused) = sidebar::focused(tx)
  {
    let beside = s.pick_beside(focused, event.key == Key::Down);

    tx.focus(sidebar::row_key(beside), true);

    return true;
  }

  if mods.alt || mods.shift {
    return !mods.alt && typed(s, event, tx);
  }

  let typing = tx.text_focused();

  if !mods.cmd
    && let Some(picker) = s.branch_picker()
  {
    let choices = picker.choices();

    let len = choices.len();

    let chosen = choices
      .get(picker.pick.at(&picker.query.text, len))
      .cloned();

    if let Some(picker) = s.branch_picker_mut()
      && picker.pick.key(&event.key, &picker.query.text, len)
    {
      return true;
    }

    if event.key == Key::Enter {
      if let Some(choice) = chosen {
        s.choose_branch(choice, tx);
      }

      return true;
    }
  }

  if !mods.cmd
    && let Some(picker) = s.picker()
  {
    let models = s.models(picker).shown;

    let len = models.len();

    let chosen = models.get(picker.pick.at(&picker.search.text, len)).map(
      |(harness, option, value)| {
        ((*harness).clone(), option.id.clone(), value.value.clone())
      },
    );

    if let Some(picker) = s.picker_mut()
      && picker.pick.key(&event.key, &picker.search.text, len)
    {
      return true;
    }

    match &event.key {
      Key::Enter => {
        if let Some((harness, option, value)) = chosen {
          s.choose_model(harness, option, value);
        }
        return true;
      }
      Key::Escape => {
        s.toggle_picker(tx);
        return true;
      }
      _ => {}
    }
  }

  if !mods.cmd
    && tx.focus_within("composer")
    && let Some(completions) = s.completions()
  {
    let len = completions.len();

    let text = s.composed().text.text.clone();

    let chosen = s.slash.at(&text, len);

    if s.slash.key(&event.key, &text, len) {
      return true;
    }

    match &event.key {
      Key::Enter | Key::Tab => {
        if s.complete(chosen, tx) {
          return true;
        }
      }
      Key::Escape => {
        s.dismissed = Some(s.composed().text.text.clone());
        return true;
      }
      _ => {}
    }
  }

  if !mods.cmd
    && tx.focus_within("composer")
    && matches!(event.key, Key::Down | Key::Up)
    && s.recall(event.key == Key::Up)
  {
    tx.focus("composer", false);
    return true;
  }

  if !mods.cmd
    && tx.focus_within("composer")
    && matches!(event.key, Key::Right | Key::Tab)
    && s.accept_suggestion()
  {
    tx.focus("composer", false);
    return true;
  }

  match (&event.key, mods.cmd) {
    (Key::Backspace, true) => {
      !typing
        && front == Layer::Page
        && s.respond(ApprovalOptionKind::RejectOnce)
    }
    (Key::Enter, true) => {
      !typing
        && front == Layer::Page
        && s.respond(ApprovalOptionKind::AllowAlways)
    }
    (Key::Enter, false) => {
      let focused = s
        .approval()
        .is_some_and(|id| tx.focus_within(&format!("approval-{id}")));

      front == Layer::Page
        && (tx.focused().is_none() || focused)
        && s.respond(ApprovalOptionKind::AllowOnce)
    }
    (Key::End | Key::Home | Key::PageDown | Key::PageUp, false) => {
      scroll(s, &event.key, tx)
    }
    (Key::Escape, false) => escape(s, unix_ms(), tx),
    (Key::Text(text), false)
      if !typing
        && s.thread().is_some()
        && s.inspecting()
        && s.surface().is_none() =>
    {
      inspector::shortcut(s, text, tx) || typed(s, event, tx)
    }
    (Key::Text(text), false) if s.selection == Selection::Inbox && !typing => {
      match text.as_str() {
        "j" => {
          s.advance(true);
          true
        }
        "k" => {
          s.advance(false);
          true
        }
        "o" => s.attended().is_some_and(|thread| {
          s.select(Selection::Thread(thread));
          true
        }),
        _ => false,
      }
    }
    (Key::Text(_), false) => typed(s, event, tx),
    _ => false,
  }
}

fn main(
  s: &State,
  theme: &Theme,
  now: i64,
  height: f32,
  inset: f32,
  narrow: bool,
  docked: bool,
) -> El {
  col()
    .key("main")
    .grow(1.0)
    .shrink()
    .min_w(0.0)
    .h_full()
    .min_h(0.0)
    .fill(theme.palette.bg_page)
    .child(header::header(s, theme, inset, narrow, docked))
    .children(
      (!matches!(s.modal, Some(Modal::Settings(_))))
        .then(|| banner::banner(s, theme))
        .flatten(),
    )
    .child(body(s, theme, now, height, narrow))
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
    .children(settings::settings(
      s,
      theme,
      cx.window_width(),
      cx.window_height(),
      band,
      cx.unix_ms(),
    ))
    .children(usage::usage(
      s,
      theme,
      cx.window_width(),
      cx.window_height(),
      band,
    ))
    .children(component::viewer::viewer(
      s,
      theme,
      cx.window_width(),
      cx.window_height(),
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

fn paste_inline(s: &State, tx: &mut Tx) -> bool {
  let focused = tx.focus_within(s.field());

  if !focused && (tx.text_focused() || s.terminal.is_some()) {
    return false;
  }

  tx.read_clipboard(move |s: &mut State, content, tx| {
    if focused {
      s.composed_mut().text.paste(content.text());
    } else if s.compose(content.text()) {
      tx.focus("composer", false);
    }
  });

  true
}

fn scroll(s: &State, key: &Key, tx: &mut Tx) -> bool {
  if s.thread().is_none()
    || !(tx.focused().is_none() || tx.focus_within("composer"))
  {
    return false;
  }

  match key {
    Key::End => tx.scroll_to_bottom("transcript"),
    Key::Home => tx.scroll_to("transcript", 0.0, 0.0),
    Key::PageDown => tx.scroll_page("transcript", 1),
    Key::PageUp => tx.scroll_page("transcript", -1),
    _ => return false,
  }

  tx.live_only();

  true
}

fn typed(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  let Key::Text(text) = &event.key else {
    return false;
  };

  let mods = event.mods;

  if mods.alt || mods.cmd || mods.ctrl || tx.text_focused() || !s.compose(text)
  {
    return false;
  }

  tx.focus("composer", false);

  true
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
      cx.window_height(),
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

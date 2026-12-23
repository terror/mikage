use super::*;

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

  if s.editing().is_some() {
    s.cancel_edit();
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
    && s.pick(index)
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

#[cfg(test)]
mod tests {
  use {
    super::{review_comment::tests::comment, *},
    indoc::indoc,
    mikage_protocol::SessionState,
    rune::{Mods, PathAction, PathRequest, PopupEntry},
    std::assert_matches,
  };

  #[test]
  fn context() {
    let mut app = TestApp::scene(scene::slash);

    let (x, y) = app.runtime.find("context").unwrap();

    app.press("composer").tap(x, y).absent("context-card");

    app.types(Key::Text("w".into()), Mods::default());

    assert_eq!(app.state().composed().text.text, "/rew");

    app.runtime.pointer_move(x, y);

    app.update(|s, tx| {
      s.poll(tx.clock() + 1.0, tx);
    });

    app.requests([Request::Command(Command::Machine)]);

    assert_eq!(
      app.texts("context-card"),
      [
        "Context",
        "82%",
        "Used",
        "164K",
        " tokens",
        "Left",
        "36K",
        " tokens",
        "Window",
        "200K",
        " tokens",
        "Last turn",
        "Input",
        "13.7K",
        " tokens",
        "Cached",
        "148K",
        " tokens",
        "Output",
        "2.1K",
        " tokens",
        "Thread cost",
        "$1.84",
        "Send /compact to free up space.",
      ],
    );

    app.runtime.pointer_move(0.0, 0.0);

    app.frame().absent("context-card");

    app
      .update(|s, _| s.select(Selection::None))
      .absent("context");
  }

  #[test]
  fn add_project() {
    let clone = CloneId::generate();

    let command = Command::CloneProject {
      root: "/src/bar".into(),
      url: "https://foo/bar.git".parse().unwrap(),
    };

    let mut app = TestApp::scene(scene::hero);

    app.command('o');

    assert_eq!(
      app.state().entries(),
      [
        Entry::Source(ProjectSource::Form(AddKind::New)),
        Entry::Source(ProjectSource::Folder),
        Entry::Source(ProjectSource::Form(AddKind::Clone)),
      ],
    );

    app
      .press("palette-2")
      .frame()
      .types(Key::Enter, Mods::default())
      .says("Enter a Git clone URL.")
      .types(Key::Text("https://foo/bar.git".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .says("Cloning\u{2026}")
      .requests([Request::Command(command.clone())])
      .reply(command.clone(), Err("baz".into()))
      .says("baz")
      .press("add-project-confirm")
      .requests([Request::Command(command.clone())])
      .reply(command, Ok(Response::CloneStarted { clone }))
      .absent("add-project")
      .event(Event::CloneStarted {
        id: clone,
        root: "/src/bar".into(),
        url: "https://foo/bar.git".parse().unwrap(),
      })
      .says("Cloning bar \u{b7} Connecting")
      .press("clone-0-cancel")
      .requests([Request::Command(Command::CancelClone { clone })]);

    let finish = |app: &mut TestApp, name: &str| {
      let (clone, project) = (CloneId::generate(), ProjectId::generate());

      let root = Utf8PathBuf::from(format!("/{name}"));

      app
        .event(Event::CloneStarted {
          id: clone,
          root: root.clone(),
          url: "https://foo/bar.git".parse().unwrap(),
        })
        .event(Event::ProjectCreated {
          id: project,
          name: name.into(),
          root,
        })
        .event(Event::CloneFinished { id: clone, project });

      project
    };

    let project = finish(&mut app, "baz");

    assert_eq!(app.state().selection, Selection::Project(project));

    app.update(|s, _| s.select(Selection::Inbox));

    let project = finish(&mut app, "qux");

    app
      .says("Cloned qux")
      .press("cloned-0-open")
      .absent("cloned-0");

    assert_eq!(app.state().selection, Selection::Project(project));

    app
      .press("composer")
      .types(Key::Text("foo".into()), Mods::default());

    finish(&mut app, "quux");

    app.says("Cloned quux");

    assert_eq!(app.state().selection, Selection::Project(project));
  }

  #[test]
  fn hero_project_menu() {
    let scratch = ProjectId::generate();

    let mut app = TestApp::scene(scene::hero);

    app
      .event(Event::ScratchCreated {
        id: scratch,
        root: "/foo".into(),
      })
      .press("hero-project")
      .menu(&["✓ mikage", "site", "-", "No project", "-", "Add project…"])
      .pick("scratch")
      .says("What should we work on?");

    assert_eq!(app.state().selection, Selection::Project(scratch));
  }

  #[test]
  fn project_scope() {
    let mut app = TestApp::scene(scene::sidebar);

    let site = app.project("site");

    app
      .press("project-scope")
      .menu(&[
        "✓ All projects",
        "-",
        "mikage",
        "No project",
        "site",
        "-",
        "Add project…",
      ])
      .pick(site);

    assert_eq!(app.state().scoped(), Some(site));

    app
      .secondary(format!("project-{site}"))
      .pick("remove")
      .press("remove-confirm")
      .requests([Request::Command(Command::RemoveProject {
        force: true,
        project: site,
      })])
      .update(|s, _| s.settings_project = Some(site));

    let model = &app.state().model;

    let removed = model
      .sessions()
      .iter()
      .filter(|(_, session)| {
        session.state == SessionState::Running
          && model.threads()[&session.thread].project == site
      })
      .map(|(id, _)| Event::SessionEnded { id: *id })
      .chain(
        model
          .threads_of(site)
          .map(|(id, _)| Event::ThreadDeleted { id }),
      )
      .chain(
        model
          .automations()
          .iter()
          .filter(|(_, automation)| automation.spec.project == site)
          .map(|(id, _)| Event::AutomationDeleted { id: *id }),
      )
      .chain([Event::ProjectRemoved { id: site }])
      .collect::<Vec<Event>>();

    for event in removed {
      app.event(event);
    }

    assert_eq!(
      (
        app.state().preferences.project_scope,
        app.state().settings_project,
      ),
      (None, None),
    );
  }

  #[test]
  fn approve() {
    #[track_caller]
    fn case(key: Key, cmd: bool, shift: bool, option: Option<&str>) {
      let mut app = TestApp::scene(scene::approval);

      let approval = app.state().approval().unwrap();

      let mods = Mods {
        cmd,
        shift,
        ..Mods::default()
      };

      let Some(option) = option else {
        app.ignores(key, mods);
        return;
      };

      app
        .takes(key, mods)
        .requests([Request::Command(Command::Resolve {
          approval,
          response: ApprovalResponse::Selected {
            option: option.into(),
          },
        })]);
    }

    case(Key::Backspace, false, false, None);
    case(Key::Backspace, true, false, Some("reject"));
    case(Key::Enter, false, false, Some("allow"));
    case(Key::Enter, false, true, None);
    case(Key::Enter, true, false, Some("always"));
  }

  #[test]
  fn layers() {
    #[track_caller]
    fn case(width: f32, open: fn(&mut State), closed: fn(&State) -> bool) {
      let mut app = TestApp::sized((width, 720.0), |s| {
        scene::approval(s);
        s.modal = Some(Modal::Settings(Pane::General));
        open(s);
      });

      let sidebar = app.state().preferences.sidebar;

      let selection = app.state().selection;

      let command = Mods {
        cmd: true,
        ..Mods::default()
      };

      app
        .types(Key::Backspace, command)
        .types(Key::Enter, Mods::default())
        .types(Key::Enter, command);

      if app.state().modal.is_some() {
        for c in ['0', 'b', 'n'] {
          app.types(Key::Command(c), command);
        }

        assert_eq!(
          (app.state().preferences.sidebar, app.state().selection),
          (sidebar, selection)
        );
      }

      assert!(!closed(app.state()));

      app.key(Key::Escape);

      assert!(closed(app.state()));
    }

    case(
      1100.0,
      |s| s.dialog = Some(Dialog::Rewind(RunId::generate())),
      |s| s.dialog.is_none() && s.modal.is_some(),
    );

    case(
      1100.0,
      |s| s.modal = Some(Modal::Usage(UsageView::default())),
      |s| s.modal.is_none(),
    );

    case(1100.0, |_| {}, |s| s.modal.is_none());

    case(
      1100.0,
      |s| {
        s.open_popover(Popover::Permissions);
        s.modal = None;
      },
      |s| s.popover().is_none(),
    );

    case(
      393.0,
      |s| {
        s.frame = Frame::Narrow {
          sheet: Visibility::Shown,
        };
        s.modal = None;
      },
      |s| s.frame.sheet() == Visibility::Hidden,
    );

    case(
      1100.0,
      |s| {
        s.diff.maximized = true;
        s.modal = None;
        s.preferences.inspector = Visibility::Shown;
      },
      |s| !s.diff.maximized,
    );

    case(
      393.0,
      |s| {
        s.modal = None;
        s.preferences.inspector = Visibility::Shown;
      },
      |s| s.preferences.inspector == Visibility::Hidden,
    );
  }

  #[test]
  fn focus() {
    #[track_caller]
    fn case(open: fn(&mut State)) {
      let mut app = TestApp::scene(scene::demo);

      app.press("composer").update(|s, _| open(s));

      let mut typed = |key: Key| {
        app.types(key, Mods::default());

        app.state().composed().text.text.clone()
      };

      assert_eq!(typed(Key::Text("foo".into())), "");

      assert_eq!(typed(Key::Escape), "");

      assert_eq!(typed(Key::Text("bar".into())), "bar");
    }

    case(|s| s.modal = Some(Modal::Settings(Pane::General)));

    case(|s| s.modal = Some(Modal::Usage(UsageView::default())));

    case(|s| {
      s.dialog = s
        .thread()
        .map(|thread| Dialog::Confirm(Confirm::DeleteThreads(vec![thread])));
    });
  }

  #[test]
  fn inside() {
    #[track_caller]
    fn case(
      key: &str,
      open: fn(&mut State, &mut Tx),
      opened: fn(&State) -> bool,
    ) {
      let mut app = TestApp::scene(scene::demo);

      app.update(open).press(key);

      assert!(opened(app.state()));
    }

    case(
      "settings-header",
      |s, _| s.modal = Some(Modal::Settings(Pane::General)),
      |s| s.modal == Some(Modal::Settings(Pane::General)),
    );

    case(
      "usage-dialog",
      |s, _| s.modal = Some(Modal::Usage(UsageView::default())),
      |s| s.modal == Some(Modal::Usage(UsageView::default())),
    );

    case(
      "delete-dialog",
      |s, _| {
        s.dialog = s
          .thread()
          .map(|thread| Dialog::Confirm(Confirm::DeleteThreads(vec![thread])));
      },
      |s| s.dialog.is_some(),
    );

    case(
      "palette-footer",
      |s, tx| s.open_palette(None, tx),
      |s| s.palette.is_some(),
    );
  }

  #[test]
  fn permissions() {
    let mut app = TestApp::scene(scene::queued);

    let thread = app.state().thread().unwrap();

    app
      .press("permissions")
      .press("permission-auto")
      .press("permission-full-access")
      .requests([Request::Command(Command::Configure {
        option: "mode".into(),
        thread,
        value: "bypassPermissions".into(),
      })])
      .key(Key::Escape);

    assert!(app.state().popover().is_none());
  }

  #[test]
  fn pick() {
    let mut app = TestApp::scene(scene::question);

    let (approval, _) = app.state().question().unwrap();

    let alt = Mods {
      alt: true,
      ..Mods::default()
    };

    app
      .ignores(Key::Text("4".into()), alt)
      .takes(Key::Text("2".into()), alt)
      .requests([Request::Command(Command::Resolve {
        approval,
        response: ApprovalResponse::Selected {
          option: "7272".into(),
        },
      })]);
  }

  #[test]
  fn picker() {
    let config =
      |app: &TestApp| app.state().choices.config(&app.state().active());

    let browse = |s: &mut State, _: &mut Tx| {
      s.dialog = None;
      s.modal = None;
      s.open_popover(Popover::Picker(Picker::default()));
    };

    let change =
      |key: SettingKey, value: SettingValue| mikage_protocol::Change {
        key,
        scope: mikage_protocol::Scope::Global,
        value: Some(value),
      };

    let mut app = TestApp::scene(|s| {
      scene::picker(s);
      s.close_popover();
    });

    app.press("model-picker").press("picker-manage");

    assert_eq!(app.state().modal, Some(Modal::Settings(Pane::Providers)));

    app.update(browse).press("picker-add-provider");

    assert_matches!(app.state().dialog, Some(Dialog::AddProvider(_)));

    app
      .update(browse)
      .absent("picker-default")
      .shown("picker-mode")
      .absent("model-claude-code-sonnet-5")
      .press(Picker::MORE)
      .shown("model-claude-code-sonnet-5")
      .press("speed-fast");

    assert_eq!(
      config(&app),
      BTreeMap::from([("speed".into(), "fast".into())]),
    );

    let favorite = change(
      SettingKey::Favorites {
        harness: "claude-code".parse().unwrap(),
      },
      vec!["sonnet".to_owned()].into(),
    );

    app
      .press("star-claude-code-sonnet")
      .requests([Request::Command(Command::ConfigureSettings {
        changes: vec![favorite.clone()],
      })])
      .event(favorite.into())
      .press("rail-favorites");

    assert_eq!(
      app
        .state()
        .models(app.state().picker().unwrap())
        .shown
        .iter()
        .map(|(_, _, value)| value.value.as_str())
        .collect::<Vec<&str>>(),
      ["sonnet"],
    );

    app.press("rail-codex").press("model-codex-gpt-6.2-sol");

    assert_eq!(app.state().active(), "codex".parse().unwrap());

    assert_eq!(
      config(&app),
      BTreeMap::from([("model".into(), "gpt-6.2-sol".into())]),
    );

    let changes = vec![
      change(SettingKey::Harness, "codex".into()),
      change(
        SettingKey::Option {
          harness: "codex".parse().unwrap(),
          option: "model".into(),
        },
        "gpt-6.2-sol".into(),
      ),
    ];

    app.press("picker-default").requests([Request::Command(
      Command::ConfigureSettings {
        changes: changes.clone(),
      },
    )]);

    assert_eq!(app.state().choices, Choices::default());

    for change in changes {
      app.event(change.into());
    }

    assert_eq!(app.state().active(), "codex".parse().unwrap());

    app
      .absent("picker-default")
      .update(|s, _| s.picker_mut().unwrap().search = TextEdit::new("sonnet"))
      .key(Key::Enter);

    assert_eq!(app.state().active(), "claude-code".parse().unwrap());

    assert_eq!(
      config(&app),
      BTreeMap::from([("model".into(), "sonnet".into())]),
    );

    app.key(Key::Escape);

    assert!(app.state().popover().is_none());
  }

  #[test]
  fn inspector() {
    fn checked(entries: &[PopupEntry]) -> Vec<String> {
      entries
        .iter()
        .flat_map(|entry| match entry {
          PopupEntry::Item(item) if item.checked => vec![item.id.clone()],
          PopupEntry::Submenu { menu, .. } => checked(menu.entries()),
          _ => Vec::new(),
        })
        .collect()
    }

    #[track_caller]
    fn case(
      app: &mut TestApp,
      key: &str,
      was: &str,
      id: &str,
      base: Option<&str>,
      scope: DiffScope,
    ) {
      app.press(key);

      assert_eq!(checked(app.runtime.popup_menu().unwrap().entries()), [was]);

      let thread = app.state().thread().unwrap();

      app.pick(id).requests([Request::Command(Command::Diff {
        options: DiffOptions {
          base: base.map(Into::into),
          ignore_whitespace: false,
          scope,
        },
        thread,
      })]);
    }

    let mut app = TestApp::scene(|s| {
      scene::inspector(s);

      s.branches.insert(
        s.project().unwrap(),
        Listing::Ready(Branches {
          current: Some("foo".into()),
          default: None,
          names: vec!["foo".into()],
          occupied: Vec::new(),
        }),
      );
    });

    let thread = app.state().thread().unwrap();

    let turns = app.state().turns(thread);

    assert_eq!(app.texts("inspector-stat"), ["+7", "-1"]);

    app
      .press("inspector-whitespace")
      .requests([Request::Command(Command::Diff {
        options: DiffOptions {
          base: None,
          ignore_whitespace: false,
          scope: DiffScope::Changes,
        },
        thread,
      })]);

    case(
      &mut app,
      "inspector-scope",
      "changes",
      "uncommitted",
      None,
      DiffScope::Uncommitted,
    );

    app.absent("inspector-base");

    case(
      &mut app,
      "inspector-scope",
      "uncommitted",
      "changes",
      None,
      DiffScope::Changes,
    );

    case(
      &mut app,
      "inspector-base",
      "automatic",
      "ref-foo",
      Some("foo"),
      DiffScope::Changes,
    );

    case(
      &mut app,
      "inspector-base",
      "ref-foo",
      "automatic",
      None,
      DiffScope::Changes,
    );

    case(
      &mut app,
      "inspector-scope",
      "changes",
      "latest",
      None,
      DiffScope::Turn {
        run: *turns.last().unwrap(),
      },
    );

    assert_eq!(app.texts("inspector-scope"), ["Latest turn"]);

    app.absent("inspector-base");

    case(
      &mut app,
      "inspector-scope",
      "latest",
      &format!("turn-{}", turns[0]),
      None,
      DiffScope::Turn { run: turns[0] },
    );

    assert_eq!(app.texts("inspector-scope"), ["Turn 1"]);

    app.press("inspector-scope");

    let Some(PopupEntry::Submenu {
      enabled: true,
      menu,
      ..
    }) = app.runtime.popup_menu().unwrap().entries().last()
    else {
      panic!("no enabled turn submenu");
    };

    assert_eq!(
      menu
        .entries()
        .iter()
        .filter_map(|entry| match entry {
          PopupEntry::Item(item) => Some((
            item.id.clone(),
            item.title.split(" · ").next().unwrap().to_owned(),
          )),
          _ => None,
        })
        .collect::<Vec<(String, String)>>(),
      turns
        .iter()
        .enumerate()
        .rev()
        .map(|(n, run)| (format!("turn-{run}"), format!("Turn {}", n + 1)))
        .collect::<Vec<(String, String)>>(),
    );
  }

  #[test]
  fn open_diff() {
    let mut app = TestApp::sized((1100.0, 1400.0), |s| {
      scene::readme(s);
      s.preferences.inspector = Visibility::Hidden;
    });

    let (run, index) = app
      .state()
      .expanded
      .iter()
      .find_map(|key| {
        let (run, index) = key.strip_prefix("run-")?.split_once("/change-")?;
        Some((run.parse::<RunId>().ok()?, index.parse::<usize>().ok()?))
      })
      .unwrap();

    app.press(format!("run-{run}/change-{index}/open"));

    assert_eq!(app.state().preferences.inspector, Visibility::Shown);

    assert_eq!(
      app.state().diff_scope(app.state().thread().unwrap()),
      Scope::Tool { index, run },
    );

    assert_eq!(
      app
        .state()
        .diff
        .state
        .files()
        .iter()
        .map(rune_kit::diff::FileDiff::path)
        .collect::<Vec<&str>>(),
      ["crates/mikage-ui/src/component/sidebar.rs"],
    );

    assert_eq!(app.texts("inspector-scope"), ["Tool call"]);
  }

  #[test]
  fn diff_tools() {
    let mut app = TestApp::scene(scene::file_tree);

    let paths = |app: &TestApp| {
      app
        .state()
        .diff
        .state
        .files()
        .iter()
        .map(|file| file.path().to_owned())
        .collect::<Vec<String>>()
    };

    assert_eq!(app.texts("inspector-tree-count"), ["4"]);

    app.press("etc/flows.md");

    assert!(!app.state().diff.state.collapsed(3));

    app.press("inspector-tests");

    assert_eq!(
      paths(&app),
      [
        "crates/mikage-ui/src/component/sidebar.rs",
        "crates/mikage-ui/src/split_view.rs",
        "etc/flows.md",
      ],
    );

    assert_eq!(app.texts("inspector-tree-count"), ["3"]);

    app
      .press("inspector-tree")
      .absent("inspector-tree-pane")
      .update(|_, tx| tx.focus("inspector-files", true))
      .command('f')
      .update(|s, tx| {
        s.find_mut().unwrap().query = TextEdit::new("split");
        s.search(tx);
      });

    assert_eq!(
      app
        .state()
        .hits()
        .into_iter()
        .map(|hit| hit.spot.site)
        .collect::<Vec<String>>(),
      [
        "change-0/+41",
        "change-0/+41",
        "change-1/+1",
        "change-2/+13"
      ],
    );

    assert!(app.state().diff.state.collapsed(1));

    app.command('g').command('g');

    assert!(!app.state().diff.state.collapsed(1));

    app.key(Key::Escape).absent("find");

    let clipboard = rune::clipboard::memory();

    app.runtime.use_clipboard(&clipboard);

    app.press("change-etc/flows.md/copy");

    assert_eq!(
      clipboard.text().as_deref().map(String::as_str),
      Some("etc/flows.md"),
    );

    app
      .secondary("change-etc/flows.md")
      .menu(&["Reveal in Finder", "-", "Copy path", "Copy relative path"])
      .pick("reveal")
      .press("change-etc/flows.md/open");

    let request = PathRequest {
      action: PathAction::Reveal,
      path: "/data/worktrees/port-sidebar-to-splitview/etc/flows.md".into(),
    };

    assert_eq!(app.runtime.take_path_requests(), [request.clone(), request]);

    app
      .update(|_, tx| tx.focus("inspector-files", true))
      .command('f')
      .shown("find")
      .press("close-inspector");

    assert!(app.state().find().is_none());

    app
      .poll()
      .requests([Request::Command(Command::Machine)])
      .update(|s, _| s.preferences.inspector = Visibility::Shown)
      .shown("inspector-files")
      .absent("find");
  }

  #[test]
  fn launcher() {
    let mut app = TestApp::scene(|s| {
      scene::inspector(s);
      s.mode = Mode::Scene;
    });

    let thread = app.state().thread().unwrap();

    app
      .press("inspector-tab-close")
      .shown("inspector-launcher")
      .absent("inspector-toolbar")
      .key(Key::Text("d".into()))
      .requests([Request::Command(Command::Diff {
        options: DiffOptions {
          base: None,
          ignore_whitespace: true,
          scope: DiffScope::Changes,
        },
        thread,
      })]);

    assert_eq!(app.state().diff.tab, Visibility::Shown);

    app.press("inspector-tab-close").key(Key::Text("t".into()));

    assert_eq!(app.state().drawers[&thread].visibility, Visibility::Shown);
  }

  #[test]
  fn inspector_states() {
    #[track_caller]
    fn case(scene: fn(&mut State), expected: &[&str]) {
      let app = TestApp::scene(scene);

      assert_eq!(
        [
          "inspector-empty",
          "inspector-error",
          "inspector-files",
          "inspector-loading",
        ]
        .into_iter()
        .filter_map(|key| match (key, app.texts(key).as_slice()) {
          (_, []) => None,
          ("inspector-files", _) => Some(key.to_owned()),
          (_, texts) => Some(format!("{key}: {}", texts.join(" "))),
        })
        .collect::<Vec<String>>(),
        expected,
      );
    }

    case(scene::inspector, &["inspector-files"]);

    case(scene::turn, &["inspector-files"]);

    case(
      scene::no_turns,
      &["inspector-empty: No completed turns yet."],
    );

    case(
      scene::diff_error,
      &["inspector-error: no common commit between `origin/main` and HEAD"],
    );

    case(
      |s| {
        scene::inspector(s);
        s.diff.thread = None;
      },
      &[],
    );

    case(
      |s| {
        scene::inspector(s);
        let thread = s.thread().unwrap();
        s.diff.request(thread, s.diff.options.clone());
      },
      &["inspector-loading: Loading changes…"],
    );
  }

  #[test]
  fn maximize() {
    TestApp::scene(scene::inspector)
      .shown("transcript")
      .shown("inspector")
      .shown("toggle-terminal")
      .press("inspector-maximize")
      .absent("transcript")
      .shown("inspector")
      .shown("toggle-terminal")
      .press("inspector-maximize")
      .shown("transcript")
      .shown("inspector")
      .shown("toggle-terminal");
  }

  #[test]
  fn resize() {
    fn drag(
      app: &mut TestApp,
      key: &str,
      dx: f32,
    ) -> (f32, f32, Option<Divider>) {
      let (x, y) = app.runtime.find(key).unwrap();

      app.runtime.pointer_down(x, y);
      app.runtime.pointer_move(x + dx, y);
      app.runtime.pointer_up(x + dx, y);

      app.runtime.frame(1.0 / 60.0);

      (
        app.state().preferences.sidebar_width,
        app.state().preferences.inspector_width,
        app.state().resizing,
      )
    }

    let mut app = TestApp::scene(scene::inspector);

    assert_eq!(drag(&mut app, "sidebar-resize", 40.0), (296.0, 540.0, None));

    assert_eq!(
      drag(&mut app, "inspector-resize", 40.0),
      (296.0, 403.0, None),
    );

    app.press("sidebar-resize").press("sidebar-resize");

    assert_eq!(app.state().preferences.sidebar_width, 256.0);
  }

  #[test]
  fn inbox() {
    let title = |app: &TestApp, thread: Option<ThreadId>| {
      app.state().model.threads()[&thread.unwrap()].title.clone()
    };

    let mut app = TestApp::scene(scene::demo);

    app.command('i');

    assert_eq!(app.state().selection, Selection::Inbox);

    assert_eq!(
      title(&app, app.state().attended()),
      "Fix flaky reconnect test",
    );

    app.key(Key::Text("j".into()));

    assert_eq!(app.state().cursor, Some(app.state().waiting()[0]));

    app.command('n');

    assert_eq!(
      app.state().selection,
      Selection::Project(app.state().project().unwrap()),
    );

    app.command('i').key(Key::Text("o".into()));

    let thread = app.state().thread();

    assert_eq!(title(&app, thread), "Fix flaky reconnect test");

    app
      .event(Event::ThreadSnoozed {
        id: thread.unwrap(),
        until: Timestamp::from(unix_ms() + 60_000),
      })
      .command('i');

    assert_eq!(app.state().attended(), None);

    app.ignores(Key::Enter, Mods::default());
  }

  #[test]
  fn nav() {
    let mut app = TestApp::scene(scene::approval);

    let waiting = app.state().selection;

    let site = app.project("site");

    app.press("automations").shown("automation-request");

    assert_eq!(app.state().selection, Selection::Automations);

    app
      .press("model-picker")
      .shown("model-menu")
      .key(Key::Escape)
      .press("inbox");

    assert_eq!(app.state().selection, Selection::Inbox);

    app.press("new-thread");

    assert_eq!(
      app.state().selection,
      Selection::Project(app.state().project().unwrap()),
    );

    app.press(format!("project-{site}"));

    assert_eq!(
      app.state().preferences.collapsed_projects,
      BTreeSet::from([site]),
    );

    app
      .secondary(format!("project-{site}"))
      .menu(&["New thread", "Copy path", "-", "Remove project…"])
      .pick("new-thread");

    assert_eq!(app.state().selection, Selection::Project(site));

    app.press(format!("new-thread-{site}"));

    assert_eq!(app.state().selection, Selection::Project(site));

    assert_eq!(
      app.state().preferences.collapsed_projects,
      BTreeSet::from([site]),
    );

    app.command('b');

    assert_eq!(app.state().preferences.sidebar, Visibility::Hidden);

    app.command('b');

    assert_eq!(app.state().preferences.sidebar, Visibility::Shown);

    app.takes(
      Key::Command('a'),
      Mods {
        cmd: true,
        shift: true,
        ..Mods::default()
      },
    );

    assert_eq!(app.state().selection, waiting);

    app.press("search");

    assert_eq!(page(app.state()), None);
  }

  #[test]
  fn palette() {
    let title = |app: &TestApp| {
      app.state().model.threads()[&app.state().thread().unwrap()]
        .title
        .clone()
    };

    let mut app = TestApp::scene(scene::demo);

    app.command('k');

    assert_eq!(page(app.state()), None);

    app
      .types(Key::Text("og images".into()), Mods::default())
      .key(Key::Down)
      .key(Key::Enter);

    assert!(app.state().palette.is_none());

    assert_eq!(title(&app), "Fix og images");

    let thread = app.state().thread().unwrap();

    let (run, _) = app.state().model.last_run(thread).unwrap();

    app
      .requests([Request::Command(Command::ViewThread { run, thread })])
      .command('1');

    assert_eq!(title(&app), "Tidy error types");

    app
      .command('k')
      .types(Key::Text("zzz".into()), Mods::default());

    assert_eq!(app.state().entries(), [Entry::Create]);

    app
      .update(|s, _| {
        s.drafts.insert(
          DraftKey::Hero,
          Draft {
            text: TextEdit::new("foo"),
            ..Draft::default()
          },
        );
      })
      .key(Key::Enter);

    assert_eq!(
      app.state().selection,
      Selection::Project(app.state().project().unwrap()),
    );

    assert_eq!(app.state().composed().text.text, "zzz\n\nfoo");

    app.command('k').key(Key::Escape);

    assert!(app.state().palette.is_none());
  }

  #[test]
  fn palette_messages() {
    let mut app = TestApp::scene(|s| {
      scene::demo(s);

      let thread = scene::titled(s, "Fix og images");

      s.select(Selection::Thread(thread));
    });

    let thread = scene::titled(app.state(), "Port sidebar to SplitView");

    app
      .command('k')
      .types(Key::Text("own glyph".into()), Mods::default());

    let (run, prompt) = app
      .state()
      .model
      .runs_of(thread)
      .map(|(id, run)| (id, run.prompt.clone()))
      .find(|(_, prompt)| prompt.contains("own glyph"))
      .unwrap();

    let site = format!("run-{run}/prompt");

    let mention = Entry::Message(Mention {
      at: run.unix_ms().unwrap(),
      author: Author::You,
      site: site.clone(),
      snippet: Snippet::new(&prompt, "own glyph").unwrap(),
      thread,
    });

    assert_eq!(app.state().entries(), [Entry::Create, mention]);

    app
      .says("You: …thread status with our own glyphs.")
      .key(Key::Down)
      .key(Key::Enter);

    assert_eq!(app.state().selection, Selection::Thread(thread));

    let find = app.state().find().unwrap();

    assert_eq!(find.query.text, "own glyph");

    assert_eq!(find.current, Some(Spot { index: 0, site }));

    app.runtime.frame(1.0);

    app.in_view("transcript", Find::CURRENT);

    app
      .command('k')
      .types(Key::Text("three sites".into()), Mods::default());

    assert_eq!(app.state().entries().len(), 2);

    app.event(Event::ThreadArchived {
      id: scene::titled(app.state(), "Profile replay allocations"),
    });

    assert_eq!(app.state().entries(), [Entry::Create]);
  }

  #[test]
  fn commit() {
    let mut app = TestApp::scene(|s| {
      scene::demo(s);
      s.preferences.sidebar = Visibility::Hidden;
    });

    let thread = app.state().thread().unwrap();

    let branch = app.state().model.threads()[&thread].branch.clone();

    let list = Command::Diff {
      options: CommitDialog::options(),
      thread,
    };

    let listed = Response::Diff {
      files: ["foo", "bar"]
        .map(|path| FileDiff {
          additions: 1,
          deletions: 0,
          patch: String::new(),
          path: path.into(),
          truncated: false,
        })
        .into(),
    };

    let reviewed = |publish: Publish| Command::Commit {
      branch: branch.clone(),
      files: Some(vec!["foo".into()]),
      message: Some("baz".into()),
      publish,
      thread,
    };

    app
      .press("details-commit")
      .requests([Request::Command(Command::Commit {
        branch: None,
        files: None,
        message: None,
        publish: Publish::PullRequest,
        thread,
      })])
      .press("details-commit-options")
      .press("git-commit")
      .absent("git-menu")
      .requests([Request::Command(list.clone())])
      .says("Loading changed files\u{2026}")
      .press("commit-changes-commit")
      .reply(list.clone(), Err("qux".into()))
      .says("Changed files could not be listed.")
      .press("commit-files-retry")
      .requests([Request::Command(list.clone())])
      .reply(list, Ok(listed))
      .press("commit-file-bar")
      .says("(1 of 2)")
      .update(|s, _| {
        s.commit_dialog_mut().unwrap().message = TextEdit::new("baz");
      })
      .press("commit-changes-push")
      .press("commit-changes-push")
      .requests([Request::Command(reviewed(Publish::Push))])
      .reply(reviewed(Publish::Push), Err("bob".into()))
      .shown("commit-changes-error")
      .says("bob")
      .types(
        Key::Enter,
        Mods {
          cmd: true,
          ..Mods::default()
        },
      )
      .requests([Request::Command(reviewed(Publish::Commit))])
      .reply(reviewed(Publish::Commit), Ok(Response::Done))
      .absent("commit-changes-dialog");
  }

  #[test]
  fn commit_in_checkout() {
    let mut app = TestApp::scene(|s| {
      scene::checkout(s);
      s.preferences.sidebar = Visibility::Hidden;
    });

    let thread = app.state().thread().unwrap();

    let (run, _) = app.state().model.last_run(thread).unwrap();

    let commit = |branch: &str, publish| {
      [Request::Command(Command::Commit {
        branch: Some(branch.into()),
        files: None,
        message: None,
        publish,
        thread,
      })]
    };

    let list = Command::Diff {
      options: CommitDialog::options(),
      thread,
    };

    let listed = Response::Diff {
      files: vec![FileDiff {
        additions: 1,
        deletions: 0,
        patch: String::new(),
        path: "foo".into(),
        truncated: false,
      }],
    };

    let switched = |branch: Option<&str>| Event::WorktreeBranched {
      branch: branch.map(Into::into),
      remote: Some("origin".into()),
      thread,
    };

    app
      .press("details-commit-options")
      .press("git-commit")
      .requests([Request::Command(list.clone())])
      .reply(list, Ok(listed))
      .says("This commits straight to main.")
      .absent("commit-changes-pr")
      .press("commit-changes-push")
      .absent("commit-dialog")
      .requests(commit("main", Publish::Push))
      .key(Key::Escape)
      .absent("commit-changes-dialog")
      .press("details-commit")
      .says("Commit to main?")
      .requests([])
      .press("commit-confirm")
      .requests(commit("main", Publish::Push))
      .press("details-commit")
      .event(switched(Some("foo")))
      .requests([Request::Command(Command::ViewThread { run, thread })])
      .absent("commit-dialog")
      .press("details-commit")
      .requests(commit("foo", Publish::PullRequest))
      .event(switched(None))
      .press("details-commit")
      .shown("details-detached")
      .requests([]);
  }

  #[test]
  fn details() {
    #[track_caller]
    fn case(sidebar: Visibility, docked: bool) {
      let mut app = TestApp::scene(|s| {
        scene::demo(s);
        s.preferences.sidebar = sidebar;
      });

      assert_eq!(app.runtime.find("details-machine").is_some(), docked);

      app
        .press("toggle-details")
        .absent("details")
        .shown("toggle-details");

      assert_eq!(app.state().preferences.details, Visibility::Hidden);
    }

    case(Visibility::Hidden, true);

    case(Visibility::Shown, false);

    let mut app = TestApp::scene(scene::pull_request);

    let thread = app.state().thread().unwrap();

    app
      .press("toggle-details")
      .requests([])
      .press("toggle-details")
      .requests([Request::Command(Command::Refresh { thread })]);

    TestApp::scene(|s| {
      scene::setup(s);
      s.preferences.sidebar = Visibility::Hidden;
    })
    .shown("details-worktree")
    .absent("details-changes");
  }

  #[test]
  fn git_options() {
    let mut app = TestApp::scene(|s| {
      scene::git_options(s);
      s.preferences.sidebar = Visibility::Hidden;
    });

    let thread = app.state().thread().unwrap();

    let push = [Request::Command(Command::Push {
      branch: None,
      thread,
    })];

    let upstream =
      |upstream: Option<Upstream>| Event::UpstreamChanged { thread, upstream };

    app
      .says("Branch is behind upstream. Pull or rebase before pushing.")
      .says("Branch has diverged from upstream. Rebase or merge first.")
      .press("git-scrim")
      .press("details-commit")
      .requests([])
      .event(upstream(Some(Upstream {
        ahead: 1,
        behind: 0,
      })))
      .press("details-commit")
      .requests(push.clone())
      .event(upstream(None))
      .press("details-commit")
      .requests([])
      .press("details-commit-options")
      .says(
        "Current branch has no upstream configured. Push with upstream first.",
      )
      .press("git-push")
      .absent("git-menu")
      .requests(push);
  }

  fn page(state: &State) -> Option<Page> {
    state.palette.as_ref().unwrap().page
  }

  #[test]
  fn switch_branch() {
    let mut app = TestApp::scene(|s| {
      scene::demo(s);
      s.preferences.sidebar = Visibility::Hidden;
    });

    let thread = app.state().thread().unwrap();

    let run = app.state().running(thread).unwrap();

    let list = Command::Branches {
      project: app.state().project().unwrap(),
      thread: Some(thread),
    };

    let listed = Response::Branches {
      branches: vec!["foo".into(), "bar".into(), "baz".into()],
      current: Some("foo".into()),
      default: None,
      occupied: vec!["bar".into()],
    };

    let switch = Command::SwitchBranch {
      branch: "baz".into(),
      thread,
    };

    app
      .press("details-branch")
      .requests([Request::Command(list.clone())])
      .says("Loading branches\u{2026}")
      .reply(list.clone(), Ok(listed.clone()))
      .says(
        "A run is queued or running in this worktree. Switch branches when it \
         finishes.",
      )
      .press("branch-row-baz")
      .event(Event::RunCompleted {
        id: run,
        stop_reason: StopReason::EndTurn,
        transcript: Transcript::default(),
      })
      .requests([Request::Command(Command::ViewThread { run, thread })])
      .update(|s, _| s.toggle_details())
      .absent("branch-menu")
      .types(Key::Down, Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([])
      .poll()
      .update(|s, _| s.toggle_details())
      .absent("branch-menu")
      .press("details-branch")
      .requests([Request::Command(list.clone())])
      .reply(list.clone(), Ok(listed.clone()))
      .key(Key::Down)
      .key(Key::Enter)
      .key(Key::Down)
      .key(Key::Enter)
      .requests([Request::Command(switch.clone())])
      .says("Switching to baz\u{2026}")
      .reply(switch.clone(), Err("qux".into()))
      .error("qux")
      .press("branch-row-baz")
      .requests([Request::Command(switch.clone())])
      .reply(switch.clone(), Ok(Response::Done))
      .absent("branch-menu");

    let create = Command::CreateBranch {
      branch: "a-b".into(),
      thread,
    };

    app
      .press("details-commit-options")
      .press("git-commit-branch")
      .absent("git-menu")
      .requests([Request::Command(list.clone())])
      .reply(list, Ok(listed))
      .update(|s, _| {
        s.branch_picker_mut().unwrap().query = TextEdit::new("a b");
      })
      .key(Key::Enter)
      .requests([Request::Command(create.clone())])
      .reply(switch, Ok(Response::Done))
      .requests([])
      .reply(create, Ok(Response::Done))
      .requests([Request::Command(Command::Commit {
        branch: Some("a-b".into()),
        files: None,
        message: None,
        publish: Publish::Commit,
        thread,
      })])
      .absent("branch-menu");
  }

  #[test]
  fn palette_pages() {
    fn text(app: &mut TestApp, text: &str) {
      app.types(Key::Text(text.into()), Mods::default());
    }

    let mut app = TestApp::scene(scene::demo);

    app.takes(
      Key::Command('a'),
      Mods {
        alt: true,
        cmd: true,
        shift: true,
        ..Mods::default()
      },
    );

    assert_eq!(page(app.state()), Some(Page::Appearance));

    assert_eq!(
      app.state().entries(),
      [
        Entry::Appearance(Appearance::System),
        Entry::Appearance(Appearance::Light),
        Entry::Appearance(Appearance::Dark),
      ],
    );

    app.key(Key::Escape);

    assert_eq!(page(app.state()), None);

    text(&mut app, "appearance");

    app.key(Key::Enter).key(Key::Down).key(Key::Enter);

    assert_eq!(app.state().preferences.appearance, Appearance::Light);

    assert!(app.state().palette.is_none());

    app
      .takes(
        Key::Command('a'),
        Mods {
          alt: true,
          cmd: true,
          ..Mods::default()
        },
      )
      .shown("palette-group-Change theme");

    text(&mut app, "paper");

    app.key(Key::Enter).command('k').shown("palette");

    text(&mut app, "change theme");

    app.key(Key::Enter).shown("palette-group-For light mode");

    text(&mut app, "clay");

    assert_eq!(
      app.state().entries(),
      [
        Entry::Theme("clay".into(), Some(Tone::Light)),
        Entry::Theme("clay".into(), Some(Tone::Dark)),
      ],
    );

    app.key(Key::Down).key(Key::Enter);

    assert_eq!(
      Tone::ALL.map(|tone| app.state().theme(tone).name.as_str()),
      ["Paper", "Clay"],
    );

    app.command('k');

    text(&mut app, "copy other");

    assert_eq!(
      app.state().entries(),
      [Entry::Action(Action::Page(Page::CopyOther))]
    );

    app.key(Key::Enter);

    assert_eq!(page(app.state()), Some(Page::CopyOther));

    assert_eq!(
      app.state().entries(),
      [
        Entry::Action(Action::CopyThreadId),
        Entry::Action(Action::CopyBranch),
        Entry::Action(Action::CopyPath),
      ],
    );

    app.key(Key::Backspace);

    assert_eq!(page(app.state()), None);

    text(&mut app, "new thread in...");

    app.key(Key::Enter);

    assert_eq!(page(app.state()), Some(Page::Projects));

    assert_eq!(
      app.state().entries(),
      [
        Entry::Project(app.project("mikage")),
        Entry::Scratch,
        Entry::Project(app.project("site")),
      ],
    );

    app.key(Key::Escape);

    text(&mut app, "settings");

    assert_eq!(
      app.state().entries(),
      [
        Entry::Action(Action::OpenSettings),
        Entry::Setting(Pane::General),
        Entry::Setting(Pane::Appearance),
        Entry::Setting(Pane::Keybindings),
        Entry::Setting(Pane::Providers),
        Entry::Setting(Pane::Tools),
        Entry::Setting(Pane::Threads),
        Entry::Setting(Pane::Worktrees),
        Entry::Setting(Pane::Archive),
        Entry::Setting(Pane::About),
      ],
    );

    app.update(|s, _| {
      s.palette.as_mut().unwrap().query = TextEdit::new("color scheme");
    });

    assert_eq!(app.state().entries(), [Entry::Setting(Pane::Appearance)]);

    app.key(Key::Enter);

    assert_eq!(app.state().modal, Some(Modal::Settings(Pane::Appearance)),);

    app.key(Key::Escape);

    assert_eq!(app.state().modal, None);
  }

  #[test]
  fn settings() {
    let mut app = TestApp::sized((1100.0, 900.0), |s| {
      scene::demo(s);

      s.editors = [Editor::Zed, Editor::Cursor].into();
    });

    app.command(',');

    assert_eq!(app.state().modal, Some(Modal::Settings(Pane::General)));

    app
      .press("settings-close")
      .press("settings")
      .press("editor-1")
      .press("notifications")
      .pick("sound")
      .press("grouping-flat")
      .press("settings-appearance")
      .press("appearance-dark")
      .press("theme-dusk")
      .press("theme-moss-light")
      .press("text-size")
      .pick("125%")
      .press("settings-close");

    assert_eq!(app.state().modal, None);

    assert_eq!(
      (
        app.state().preferences.appearance,
        app.state().preferences.editor.as_deref(),
        app.state().preferences.grouping,
        app.state().preferences.notifications,
        app.state().preferences.text_size,
        app.state().theme(Tone::Dark).name.as_str(),
        app.state().theme(Tone::Light).name.as_str(),
      ),
      (
        Appearance::Dark,
        Some("Cursor"),
        Grouping::Flat,
        NotificationMode::Sound,
        TextSize::Larger,
        "Dusk",
        "Moss",
      ),
    );
  }

  #[test]
  fn about() {
    let mut app = TestApp::scene(|s| {
      scene::about(s);

      s.releases = Some(Arc::new(Canned(Some("1.3.0".parse().unwrap()))));

      s.version = "1.2.3".parse().unwrap();
    });

    app
      .says("Version 1.2.3")
      .says("Current version of the application.")
      .says("/data")
      .absent("update")
      .press("about-update")
      .poll()
      .requests([Request::Command(Command::Machine)])
      .says("Update 1.3.0 available.")
      .says("Download")
      .press("update-check")
      .press("settings-close")
      .press("update");

    assert_eq!(
      (&app.state().modal, app.state().preferences.update_check,),
      (&Some(Modal::Settings(Pane::About)), UpdateCheck::Manual),
    );

    let mut app = TestApp::scene(|s| {
      scene::about_command(s);

      s.preferences.latest_release = Some("1.3.0".parse().unwrap());

      s.version = "1.2.3".parse().unwrap();
    });

    let clipboard = rune::clipboard::memory();

    app.runtime.use_clipboard(&clipboard);

    app
      .says(
        "Update 1.3.0 available. Run this to install it:\nbrew upgrade \
         terror/tap/mikage",
      )
      .says("Copy command")
      .press("about-update")
      .says("Copied");

    assert_eq!(
      clipboard.text().as_deref().map(String::as_str),
      Some("brew upgrade terror/tap/mikage"),
    );

    TestApp::scene(|s| {
      scene::demo(s);

      s.modal = Some(Modal::Settings(Pane::About));
    })
    .absent("about-update")
    .absent("update-check")
    .absent("about-data");
  }

  #[test]
  fn mcp_servers() {
    let command =
      |changes: &[(&str, Option<SettingValue>)]| Command::ConfigureSettings {
        changes: changes
          .iter()
          .map(|(key, value)| mikage_protocol::Change {
            key: key.parse().unwrap(),
            scope: mikage_protocol::Scope::Global,
            value: value.clone(),
          })
          .collect(),
      };

    let changes = |changes: &[(&str, Option<SettingValue>)]| {
      [Request::Command(command(changes))]
    };

    let add = [("mcp.foo.url", Some(SettingValue::from("https://foo")))];

    let mut app = TestApp::scene(scene::mcp_servers);

    app
      .press("mcp-postgres/enabled")
      .requests(changes(&[("mcp.postgres.enabled", None)]))
      .press("mcp-files/enabled")
      .requests(changes(&[(
        "mcp.files.enabled",
        Some(SettingValue::Bool(false)),
      )]))
      .press("mcp-docs/remove")
      .press("mcp-remove-confirm")
      .requests(changes(&[
        ("mcp.docs.header.Authorization", None),
        ("mcp.docs.url", None),
      ]))
      .press("mcp-add")
      .press("mcp-form/kind-url")
      .update(|s, _| {
        let form = s.mcp_form_mut();
        form.name = TextEdit::new("docs");
        form.url = TextEdit::new("https://foo");
      })
      .press("mcp-form-save")
      .says("`docs` already exists.")
      .requests([])
      .update(|s, _| s.mcp_form_mut().name = TextEdit::new("foo"))
      .press("mcp-form-save")
      .requests(changes(&add))
      .reply(command(&add), Err("bar".into()))
      .shown("mcp-form-error")
      .says("bar")
      .press("mcp-form-save")
      .requests(changes(&add))
      .reply(command(&add), Ok(Response::Done))
      .absent("mcp-form-dialog")
      .press("mcp-files/edit")
      .says("Edit files")
      .absent("mcp-form/name")
      .press("mcp-form-save")
      .requests([])
      .absent("mcp-form-dialog");
  }

  #[test]
  fn keybindings() {
    let chords =
      |app: &TestApp, action: Action| app.state().keymap.chords(action);

    let mut app = TestApp::sized((1100.0, 900.0), scene::keybindings);

    app
      .press("keybinding-key-toggle-sidebar")
      .says("Press keys…")
      .key(Key::Escape);

    assert_eq!(
      (&app.state().modal, app.state().rebind),
      (&Some(Modal::Settings(Pane::Keybindings)), None),
    );

    app
      .press("keybinding-key-toggle-sidebar")
      .command('q')
      .says("⌘Q is reserved by the system.")
      .key(Key::Text("a".into()))
      .says(
        "A shortcut is ⌘ with a letter, digit or symbol, or a function key.",
      )
      .command('d')
      .says("Conflicts with Toggle diff panel.");

    assert_eq!(app.state().keymap, Keymap::default());

    app.press("keybinding-replace").key(Key::Escape);

    assert_eq!(
      (
        &app.state().modal,
        chords(&app, Action::ToggleSidebar),
        chords(&app, Action::ToggleInspector),
      ),
      (&None, vec![Chord::command('d')], Vec::new()),
    );

    app.command('d').ignores(
      Key::Command('b'),
      Mods {
        cmd: true,
        ..Mods::default()
      },
    );

    assert_eq!(app.state().preferences.sidebar, Visibility::Hidden);

    app
      .update(|s, _| s.modal = Some(Modal::Settings(Pane::Keybindings)))
      .press("keybinding-more-toggle-diff-panel")
      .menu(&["Reset to default"])
      .pick("reset")
      .says("Conflicts with Toggle sidebar.")
      .press("keybinding-cancel")
      .press("keybinding-more-toggle-sidebar")
      .menu(&["Reset to default", "Unassign"])
      .pick("unassign");

    assert_eq!(chords(&app, Action::ToggleSidebar), Vec::new());

    app.press("keybindings-reset-all");

    assert_eq!(app.state().keymap, Keymap::default());

    app
      .update(|s, _| {
        s.modal = None;
        s.bind(Action::OpenPalette, Binding::Key(Chord::command('y')));
      })
      .command('y');

    assert!(app.state().palette.is_some());

    app.command('y');

    assert!(app.state().palette.is_none());
  }

  #[test]
  fn defaults() {
    #[track_caller]
    fn settle(
      app: &mut TestApp,
      scope: mikage_protocol::Scope,
      key: SettingKey,
      value: Option<&str>,
    ) {
      let change = mikage_protocol::Change {
        value: value.map(|value| key.value(value)),
        key,
        scope,
      };

      app
        .requests([Request::Command(Command::ConfigureSettings {
          changes: vec![change.clone()],
        })])
        .event(change.into());
    }

    let mut app = TestApp::sized((1100.0, 900.0), |s| {
      scene::picker(s);
      s.close_popover();
      s.modal = Some(Modal::Settings(Pane::Threads));
    });

    let project = app.state().projects()[0];

    let global = mikage_protocol::Scope::Global;

    let scope = mikage_protocol::Scope::Project(project);

    app.press("default-harness").pick("codex");

    settle(&mut app, global, SettingKey::Harness, Some("codex"));

    app.press("default-option-model").pick("gpt-6.2-sol");

    settle(
      &mut app,
      global,
      SettingKey::Option {
        harness: "codex".parse().unwrap(),
        option: "model".into(),
      },
      Some("gpt-6.2-sol"),
    );

    app.press("settle-inactive");

    settle(&mut app, global, SettingKey::SettleInactive, Some("off"));

    app.press("settle-inactive");

    settle(&mut app, global, SettingKey::SettleInactive, Some("7"));

    app.press("threads-scope").pick(project);

    assert_eq!(app.state().settings_project, Some(project));

    app.press("settle-inactive");

    settle(&mut app, scope, SettingKey::SettleInactive, Some("off"));

    app.press("settle-inactive-reset");

    settle(&mut app, scope, SettingKey::SettleInactive, None);

    app.press("default-harness").pick("claude-code");

    settle(&mut app, scope, SettingKey::Harness, Some("claude-code"));

    app
      .press("default-harness")
      .menu(&[
        "Use All projects",
        "-",
        "Antigravity",
        "✓ Claude",
        "Codex",
        "Cursor",
        "fx",
        "Kiro",
        "OpenCode",
        "Pi",
      ])
      .pick("reset");

    settle(&mut app, scope, SettingKey::Harness, None);

    assert_eq!(
      app.state().model.settings().harness(Some(project)),
      "codex".parse().unwrap(),
    );

    app
      .press("settings-providers")
      .update(|s, _| s.choices.choose("claude-code".parse().unwrap()))
      .press("reprobe-15");

    assert_eq!(app.state().active(), "claude-code".parse().unwrap());

    settle(&mut app, global, SettingKey::Reprobe, Some("15"));

    app.press("settings-general").press("agents.keep-awake");

    settle(&mut app, global, SettingKey::KeepAwake, Some("false"));

    app.press("agents.keep-awake");

    settle(&mut app, global, SettingKey::KeepAwake, Some("true"));
  }

  #[test]
  fn cleanup_days_stay_with_scope() {
    let days = |project: ProjectId, days: u64| mikage_protocol::Change {
      key: SettingKey::DeleteInactive,
      scope: mikage_protocol::Scope::Project(project),
      value: Some(SettingValue::Integer(days)),
    };

    let mut app = TestApp::scene(|s| {
      scene::worktrees(s);

      let projects = s.projects();

      for change in [days(projects[0], 10), days(projects[1], 20)] {
        let custom = mikage_protocol::Change {
          key: SettingKey::Cleanup,
          value: Some("custom".to_owned().into()),
          ..change.clone()
        };

        s.model.apply(&custom.into()).unwrap();
        s.model.apply(&change.into()).unwrap();
      }

      s.settings_project = Some(projects[0]);
    });

    let [first, second] = [0, 1].map(|index| app.state().projects()[index]);

    app
      .press("delete-inactive-days")
      .types(Key::Backspace, Mods::default())
      .types(Key::Backspace, Mods::default())
      .types(Key::Text("15".into()), Mods::default())
      .press("worktrees-scope")
      .pick(second)
      .press("delete-inactive-days")
      .press("settings-general")
      .requests([Request::Command(Command::ConfigureSettings {
        changes: vec![days(first, 15)],
      })]);
  }

  #[test]
  fn worktree_creation() {
    let change = |key: SettingKey, value: SettingValue| {
      Request::Command(Command::ConfigureSettings {
        changes: vec![mikage_protocol::Change {
          key,
          scope: mikage_protocol::Scope::Global,
          value: Some(value),
        }],
      })
    };

    TestApp::scene(scene::worktrees)
      .press("worktree.start-from-remote")
      .requests([change(
        SettingKey::StartFromRemote,
        SettingValue::Bool(false),
      )])
      .press("branch-prefix")
      .types(Key::Text("/".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([])
      .types(Key::Text("/foo/".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([change(SettingKey::BranchPrefix, "mikage/foo".into())]);
  }

  #[test]
  fn cleanup_days_keep_what_was_typed() {
    let days = |days: u64| mikage_protocol::Change {
      key: SettingKey::DeleteInactive,
      scope: mikage_protocol::Scope::Global,
      value: Some(SettingValue::Integer(days)),
    };

    let mut app = TestApp::scene(scene::worktrees);

    app
      .press("delete-inactive-days")
      .types(Key::Backspace, Mods::default())
      .types(Key::Backspace, Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([]);

    assert_eq!(app.texts("delete-inactive-days"), ["14"]);

    app
      .types(Key::Backspace, Mods::default())
      .types(Key::Backspace, Mods::default())
      .types(Key::Text("7".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([Request::Command(Command::ConfigureSettings {
        changes: vec![days(7)],
      })]);

    assert_eq!(app.texts("delete-inactive-days"), ["7"]);

    app
      .update(|s, _| s.model.apply(&days(7).into()).unwrap())
      .press("settings-general")
      .press("settings-worktrees")
      .requests([]);

    assert_eq!(app.texts("delete-inactive-days"), ["7"]);
  }

  #[test]
  fn escape() {
    let mut app = TestApp::scene(|s| {
      scene::demo(s);
      s.open_popover(Popover::Picker(Picker::default()));
    });

    let run = app.state().running(app.state().thread().unwrap()).unwrap();

    app.key(Key::Escape);

    assert!(app.state().popover().is_none());

    app
      .update(|s, _| s.composed_mut().text = TextEdit::new("foo"))
      .ignores(Key::Escape, Mods::default())
      .update(|s, _| {
        let draft = s.composed_mut();
        draft.review.comments.push(comment("foo"));
        draft.text = TextEdit::default();
      })
      .ignores(Key::Escape, Mods::default())
      .update(|s, _| {
        let draft = s.composed_mut();
        let review = &mut draft.review;
        draft.fresh = true;
        review.writing = review.comments.pop().as_ref().map(CommentBox::from);
      })
      .key(Key::Escape)
      .update(|s, _| assert!(!s.fresh()))
      .key(Key::Escape)
      .requests([Request::Command(Command::Stop { run })]);
  }

  #[test]
  fn branch() {
    #[track_caller]
    fn case(current: Option<&str>, expected: &str) {
      let app = TestApp::scene(|s| {
        scene::hero(s);

        s.branches.insert(
          s.hero().unwrap(),
          Listing::Ready(Branches {
            current: current.map(Into::into),
            default: None,
            names: vec!["foo".into()],
            occupied: Vec::new(),
          }),
        );
      });

      assert_eq!(app.texts("/branch/"), [expected]);
    }

    case(Some("foo"), "foo");

    case(None, "HEAD");
  }

  #[test]
  fn placement() {
    let mut app = TestApp::scene(scene::hero);

    let project = app.state().hero().unwrap();

    app
      .update(|s, _| scene::list_branches(s, project))
      .shown("branch")
      .press("placement")
      .says("Your own files in /src/mikage, on main")
      .press("placement-checkout")
      .absent("placement-menu")
      .absent("branch")
      .update(|s, tx| {
        s.composed_mut().text = TextEdit::new("foo");
        s.submit(false, tx);
      })
      .requests([Request::Create(NewThread {
        config: BTreeMap::new(),
        draft: DraftKey::Hero,
        harness: "claude-code".parse().unwrap(),
        placement: Placement::Checkout,
        project,
        prompt: Prompt {
          attachments: Vec::new(),
          fresh: false,
          text: "foo".into(),
        },
      })])
      .update(|s, _| s.select(Selection::Project(project)));

    assert_eq!(
      app.state().placement(project),
      Placement::Worktree { base: None },
    );
  }

  #[test]
  fn rewind_in_checkout() {
    TestApp::scene(scene::checkout_rewind)
      .shown("rewind-keep")
      .absent("rewind-files");
  }

  #[test]
  fn shared_checkout() {
    let mut app = TestApp::scene(|s| {
      scene::checkout_shared(s);
      s.preferences.sidebar = Visibility::Hidden;
    });

    let (neighbor, _) = app.state().neighbor().unwrap();

    app
      .press("details-commit")
      .requests([])
      .press("neighbor-open")
      .requests([Request::Command(Command::Refresh { thread: neighbor })]);

    assert_eq!(app.state().thread(), Some(neighbor));

    TestApp::scene(|s| {
      scene::checkout_shared(s);

      let (neighbor, _) = s.neighbor().unwrap();

      let (run, _) = s.model.running(neighbor).unwrap();

      for event in [
        Event::RunQueued {
          attachments: Vec::new(),
          fresh: false,
          id: RunId::generate(),
          origin: Origin::User,
          prompt: "foo".into(),
          steer: false,
          thread: neighbor,
        },
        Event::QueuePaused { thread: neighbor },
        Event::RunLimited {
          id: run,
          message: "bar".into(),
          resets: None,
          transcript: Transcript::default(),
        },
      ] {
        s.model.apply(&event).unwrap();
      }
    })
    .says("has queued messages for this checkout");
  }

  #[test]
  fn branch_stays_with_project() {
    let mut app = TestApp::scene(|s| {
      scene::hero(s);

      s.select(Selection::None);

      s.branches.insert(
        s.hero().unwrap(),
        Listing::Ready(Branches {
          current: Some("main".into()),
          default: None,
          names: vec!["foo".into()],
          occupied: Vec::new(),
        }),
      );
    });

    let hero = app.state().hero().unwrap();

    let project = app
      .state()
      .projects()
      .into_iter()
      .find(|project| *project != hero)
      .unwrap();

    app
      .press("branch")
      .pick("foo")
      .event(Event::ThreadCreated {
        id: ThreadId::generate(),
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/bar".into(),
      })
      .update(|s, tx| {
        s.composed_mut().text = TextEdit::new("baz");
        s.submit(false, tx);
      })
      .requests([Request::Create(NewThread {
        config: BTreeMap::new(),
        draft: DraftKey::Hero,
        harness: "claude-code".parse().unwrap(),
        placement: Placement::Worktree { base: None },
        project,
        prompt: Prompt {
          attachments: Vec::new(),
          fresh: false,
          text: "baz".into(),
        },
      })]);
  }

  #[test]
  fn branches_listed_again() {
    let mut app = TestApp::scene(scene::hero);

    let command = Command::Branches {
      project: app.state().hero().unwrap(),
      thread: None,
    };

    app
      .poll()
      .requests([Request::Command(command.clone())])
      .reply(command.clone(), Err("foo".into()))
      .error("foo")
      .press("branch")
      .requests([Request::Command(command)]);
  }

  #[test]
  fn new_thread() {
    #[track_caller]
    fn case(open: fn(&mut TestApp, ProjectId), name: &str) {
      let mut app = TestApp::scene(scene::demo);

      let project = app.project(name);

      open(&mut app, project);

      app.types(Key::Text("foo".into()), Mods::default());

      assert_eq!(app.state().selection, Selection::Project(project));

      assert_eq!(app.state().composed().text.text, "foo");
    }

    case(
      |app, _| {
        app.command('n');
      },
      "mikage",
    );

    case(
      |app, _| {
        app.takes(
          Key::Command('n'),
          Mods {
            cmd: true,
            shift: true,
            ..Mods::default()
          },
        );
      },
      "mikage",
    );

    case(
      |app, project| {
        app
          .takes(
            Key::Command('n'),
            Mods {
              alt: true,
              cmd: true,
              ..Mods::default()
            },
          )
          .requests([Request::Scratch { select: true }])
          .message(Message::Select(Selection::Project(project)))
          .requests([Request::Command(Command::Branches {
            project,
            thread: None,
          })]);
      },
      "site",
    );

    case(
      |app, project| {
        app
          .message(Message::Reply {
            command: Command::OpenProject {
              root: "/foo".into(),
            },
            result: Ok(Response::ProjectOpened { project }),
          })
          .requests([Request::Command(Command::Branches {
            project,
            thread: None,
          })]);
      },
      "site",
    );
  }

  #[test]
  fn side_chat() {
    let mut app = TestApp::scene(scene::demo);

    let source = app.state().thread().unwrap();

    let Thread {
      project, worktree, ..
    } = app.state().model.threads()[&source].clone();

    let start = |text: &str| Command::StartSideChat {
      attachments: Vec::new(),
      text: text.parse().unwrap(),
      thread: source,
    };

    let ask = |app: &mut TestApp, field: &str, text: &str| {
      app
        .press(field)
        .types(Key::Text(text.into()), Mods::default())
        .types(Key::Enter, Mods::default());
    };

    ask(&mut app, "composer", "/btw foo");

    app
      .requests([Request::Command(start("foo"))])
      .update(|s, _| assert!(s.composed().is_empty()))
      .reply(start("foo"), Err("bar".into()))
      .error("Could not start a side chat: bar");

    assert_eq!(app.state().composed().text.text, "/side foo");

    app.update(|s, _| s.composed_mut().text = TextEdit::default());

    let side = ThreadId::generate();

    app
      .event(Event::ThreadCreated {
        id: side,
        parent: Some(source),
        pending: false,
        project,
        title: "foo".into(),
        worktree,
      })
      .event(Event::SideChatStarted { id: side })
      .absent("side-chat")
      .message(Message::Reply {
        command: start(""),
        result: Ok(Response::ThreadCreated { thread: side }),
      })
      .shown("side-chat")
      .types(Key::Text("bar".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([
        Request::Command(Command::Machine),
        Request::Command(Command::Send {
          attachments: Vec::new(),
          harness: Some(HarnessName::default_harness()),
          mode: SendMode::Queue,
          text: "bar".parse().unwrap(),
          thread: side,
        }),
      ]);

    assert_eq!(app.state().selection, Selection::Thread(source));

    ask(&mut app, "side-composer", "/side baz");

    app
      .requests([Request::Command(start("baz"))])
      .press("toggle-panel")
      .absent("side-chat")
      .shown("inspector")
      .update(|s, _| {
        s.sides.insert(source, side);
      })
      .absent("inspector")
      .press("close-side-chat")
      .shown("inspector")
      .requests([Request::Command(Command::Diff {
        options: DiffOptions {
          ignore_whitespace: true,
          ..DiffOptions::default()
        },
        thread: source,
      })])
      .update(|s, _| {
        s.preferences.inspector = Visibility::Hidden;
        s.sides.insert(source, side);
      })
      .press("side-chat-open")
      .absent("side-chat")
      .press("open-parent")
      .absent("side-chat");

    assert_eq!(app.state().selection, Selection::Thread(source));
  }

  #[test]
  fn side_chat_escape() {
    let mut app = TestApp::scene(scene::side_chat);

    let side = app.state().side_chat().unwrap();

    let session = app.state().model.live_sessions(side).next().unwrap().0;

    let (answered, _) = app.state().model.last_run(side).unwrap();

    let run = RunId::generate();

    app
      .event(Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: run,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread: side,
      })
      .event(Event::RunStarted {
        id: run,
        prompt: "foo".into(),
        session,
      })
      .press("side-composer")
      .key(Key::Escape)
      .requests([
        Request::Command(Command::ViewThread {
          run: answered,
          thread: side,
        }),
        Request::Command(Command::Stop { run }),
      ])
      .shown("side-chat")
      .key(Key::Escape)
      .absent("side-chat");
  }

  #[test]
  fn slash() {
    #[track_caller]
    fn case(completion: Key) {
      let mut app = TestApp::scene(scene::slash);

      app
        .press("composer")
        .types(completion, Mods::default())
        .types(Key::Text("foo".into()), Mods::default());

      assert_eq!(app.state().composed().text.text, "/review foo");
    }

    case(Key::Enter);

    case(Key::Tab);
  }

  #[test]
  fn builtins() {
    let mut app = TestApp::scene(scene::slash);

    let thread = app.state().thread().unwrap();

    let ask = |app: &mut TestApp, text: &str| {
      app
        .update(|s, _| s.composed_mut().text = TextEdit::default())
        .press("composer")
        .types(Key::Text(text.into()), Mods::default())
        .types(Key::Enter, Mods::default());
    };

    ask(&mut app, "/mo");

    app
      .shown("model-menu")
      .types(Key::Text("son".into()), Mods::default());

    assert_eq!(app.state().picker().unwrap().search.text, "son");

    assert_eq!(app.state().composed().text.text, "");

    app.key(Key::Escape).absent("model-menu");

    ask(&mut app, "/model claude");

    assert_eq!(app.state().picker().unwrap().search.text, "claude");

    app.key(Key::Escape);

    ask(&mut app, "/Model haiku");

    ask(&mut app, "/fork");

    let session = app.state().model.live_sessions(thread).next().unwrap().0;

    let (run, _) = app.state().model.last_run(thread).unwrap();

    app.absent("model-menu").event(Event::SessionCommands {
      commands: vec![SlashCommand {
        description: "foo".into(),
        hint: None,
        name: "model".into(),
      }],
      id: session,
    });

    ask(&mut app, "/model haiku");

    app.requests([
      Request::Command(Command::Configure {
        option: "model".into(),
        thread,
        value: "haiku".into(),
      }),
      Request::Command(Command::ForkThread { run: None, thread }),
      Request::Command(Command::ViewThread { run, thread }),
      Request::Command(Command::Send {
        attachments: Vec::new(),
        harness: Some(HarnessName::default_harness()),
        mode: SendMode::Queue,
        text: "/model haiku".parse().unwrap(),
        thread,
      }),
    ]);
  }

  #[test]
  fn file() {
    let mut app = TestApp::scene(scene::demo);

    let (project, thread) = app.state().scope().unwrap();

    let read = Command::ReadFile {
      path: "baz/foo.md".into(),
      thread: thread.unwrap(),
    };

    let types = |app: &mut TestApp, text: &str| {
      app.types(Key::Text(text.into()), Mods::default());
    };

    app
      .command('p')
      .poll()
      .requests([
        Request::Command(Command::Files { project, thread }),
        Request::Command(Command::Machine),
      ])
      .says("Searching workspace files...")
      .reply(
        Command::Files { project, thread },
        Ok(Response::Files {
          files: vec!["bar".into(), "baz/foo.md".into()],
        }),
      );

    types(&mut app, "foo");

    assert_eq!(app.texts("palette-0"), ["foo.md", "baz"]);

    app
      .types(Key::Enter, Mods::default())
      .requests([Request::Command(read.clone())])
      .shown("file-loading")
      .reply(read.clone(), Err("bar".into()))
      .says("bar")
      .press("file-retry")
      .requests([Request::Command(read.clone())])
      .reply(
        read.clone(),
        Ok(Response::File {
          contents: FileContents::Text {
            text: "# bar\nbaz\n".into(),
            truncated: true,
          },
          size: 2_000_000,
        }),
      )
      .says("Showing the first 10 B of 2.0 MB.");

    assert_eq!(app.texts("file-meta"), ["2 lines · 2.0 MB"]);

    let [x, y, width, height] = app
      .runtime
      .elements()
      .into_iter()
      .find(|element| element.path.ends_with("df0.n2/new/n"))
      .unwrap()
      .rect;

    app.tap(x + width / 2.0, y + height / 2.0).frame();

    types(&mut app, "qux");

    app.types(
      Key::Enter,
      Mods {
        cmd: true,
        ..Mods::default()
      },
    );

    let comment = app.state().review(thread.unwrap()).comments[0].clone();

    assert_eq!(
      app.texts(&format!("attachments/comment-{}", comment.id)),
      ["foo.md", "L2"],
    );

    assert_eq!(
      comment.to_string(),
      indoc! {"
        Review comment on `baz/foo.md`, L2:

        ```md
        baz
        ```

        qux"},
    );

    app
      .press("file-render")
      .shown("file-preview")
      .press("inspector-tab")
      .requests([
        Request::Command(read),
        Request::Command(Command::Diff {
          options: DiffOptions {
            base: None,
            ignore_whitespace: true,
            scope: DiffScope::Changes,
          },
          thread: thread.unwrap(),
        }),
      ])
      .shown("inspector-toolbar")
      .press("inspector-tab-file-close")
      .absent("inspector-tab-file");
  }

  #[test]
  fn file_link() {
    let mut app = TestApp::sized((1100.0, 1400.0), |s| {
      scene::readme(s);
      s.editors = vec![Editor::Zed];
      s.preferences.inspector = Visibility::Hidden;
    });

    let thread = app.state().thread().unwrap();

    let [x, y, width, height] = app
      .runtime
      .elements()
      .into_iter()
      .find(|element| element.path.ends_with("#link-0"))
      .unwrap()
      .rect;

    let (x, y) = (x + width / 2.0, y + height / 2.0);

    app.runtime.secondary_down(x, y);

    app.runtime.secondary_up(x, y);

    app
      .frame()
      .menu(&[
        "Open in Zed",
        "View in mikage",
        "Reveal in Finder",
        "-",
        "Copy relative path",
        "Copy full path",
      ])
      .pick("view")
      .requests([Request::Command(Command::ReadFile {
        path: "crates/mikage-ui/src/sidebar.rs".into(),
        thread,
      })])
      .shown("file-loading");
  }

  #[test]
  fn slash_files_refused() {
    let mut app = TestApp::scene(|s| {
      scene::demo(s);
      s.composed_mut().text = TextEdit::new("@");
    });

    let (project, thread) = app.state().scope().unwrap();

    app
      .reply(Command::Files { project, thread }, Err("foo".into()))
      .error("foo")
      .says("Could not list files.");
  }

  #[test]
  fn limit() {
    let mut app = TestApp::scene(scene::limited);

    let thread = app.state().thread().unwrap();

    let (run, limit) = app.state().model.limit(thread).unwrap();

    let at = limit.at().unwrap();

    let resume =
      |when| [Request::Command(Command::ResumeLimited { thread, when })];

    let snooze = || {
      [Request::Command(Command::SnoozeThread {
        thread,
        until: Some(at),
      })]
    };

    app
      .event(Event::ThreadViewed { run, thread })
      .says("Queued messages are paused.")
      .press(format!("run-{run}/resume-at-reset"))
      .requests(resume(ResumeWhen::AtReset))
      .press(format!("run-{run}/snooze"))
      .requests(snooze())
      .event(Event::ThreadSnoozed {
        id: thread,
        until: Timestamp::from(i64::from(at) + 1),
      })
      .press(format!("run-{run}/snooze"))
      .requests(snooze())
      .event(Event::ThreadSnoozed {
        id: thread,
        until: at,
      })
      .absent(&format!("run-{run}/snooze"))
      .press(format!("run-{run}/try-now"))
      .requests(resume(ResumeWhen::Now))
      .event(Event::QueueResuming { at, thread })
      .absent(&format!("run-{run}/try-now"))
      .press(format!("run-{run}/cancel-resume"))
      .requests(resume(ResumeWhen::Never));

    let app = TestApp::scene(|s| {
      scene::limited(s);

      let thread = s.thread().unwrap();

      let queued = s.queued(thread)[0].0;

      let session = s.model.live_sessions(thread).next().unwrap().0;

      for event in [
        Event::QueueResumed { thread },
        Event::RunStarted {
          id: queued,
          prompt: "foo".into(),
          session,
        },
        Event::RunLimited {
          id: queued,
          message: "bar".into(),
          resets: None,
          transcript: Transcript::default(),
        },
      ] {
        s.model.apply(&event).unwrap();
      }
    });

    let thread = app.state().thread().unwrap();

    let (run, _) = app.state().model.limit(thread).unwrap();

    assert_eq!(
      app.texts(&format!("run-{run}%2Flimited")),
      ["Usage limit reached", "bar", "Try now"],
    );
  }

  #[test]
  fn queue() {
    #[track_caller]
    fn case(
      scene: fn(&mut State),
      target: fn(&State) -> String,
      steer: bool,
      expected: fn(&State) -> Vec<Request>,
    ) {
      let mut app = TestApp::scene(|s| {
        scene(s);
        s.preferences.follow_up = FollowUp::Queue;
      });

      let target = target(app.state());

      let expected = expected(app.state());

      app.press(target);

      if steer {
        app.types(
          Key::Enter,
          Mods {
            cmd: true,
            ..Mods::default()
          },
        );
      }

      app.requests(expected);
    }

    fn first(s: &State) -> RunId {
      s.queued(s.thread().unwrap())[0].0
    }

    fn stopped(s: &State) -> (RunId, &Run) {
      s.model
        .runs()
        .iter()
        .find(|(_, run)| {
          run.thread == s.thread().unwrap()
            && run.state
              == RunState::Completed {
                stop_reason: StopReason::Cancelled,
              }
        })
        .map(|(id, run)| (*id, run))
        .unwrap()
    }

    fn background(s: &State) -> SessionId {
      s.model.jobs(s.thread().unwrap()).unwrap().0
    }

    fn stuck(s: &mut State) {
      scene::queued(s);
      let run = s.running(s.thread().unwrap()).unwrap();
      s.stopping.insert(run, 0);
    }

    case(
      scene::queued,
      |_| "composer".into(),
      true,
      |s| {
        vec![Request::Command(Command::Send {
          attachments: Vec::new(),
          harness: Some(s.active()),
          mode: SendMode::Steer,
          text: "Skip the warmup pass.".parse().unwrap(),
          thread: s.thread().unwrap(),
        })]
      },
    );

    case(
      scene::queued,
      |_| "model-picker".into(),
      true,
      |_| Vec::new(),
    );

    case(
      scene::queued,
      |s| format!("queued-{}/remove", first(s)),
      false,
      |s| vec![Request::Command(Command::Cancel { run: first(s) })],
    );

    case(
      scene::queued,
      |s| format!("queued-{}/now", first(s)),
      false,
      |s| vec![Request::Command(Command::SteerRun { run: first(s) })],
    );

    case(
      scene::queued,
      |s| format!("queued-{}/down", first(s)),
      false,
      |s| {
        vec![Request::Command(Command::MoveRun {
          before: None,
          run: first(s),
        })]
      },
    );

    case(
      scene::queued_many,
      |s| format!("queued-{}/up", s.queued(s.thread().unwrap())[2].0),
      false,
      |s| {
        let queued = s.queued(s.thread().unwrap());

        vec![Request::Command(Command::MoveRun {
          before: Some(queued[1].0),
          run: queued[2].0,
        })]
      },
    );

    case(
      scene::paused,
      |_| "resume".into(),
      false,
      |s| {
        vec![Request::Command(Command::Resume {
          thread: s.thread().unwrap(),
        })]
      },
    );

    case(
      scene::paused,
      |s| format!("run-{}/retry", stopped(s).0),
      false,
      |s| {
        vec![Request::Command(Command::Send {
          attachments: stopped(s).1.attachments.clone(),
          harness: Some(s.active()),
          mode: SendMode::Queue,
          text: stopped(s).1.prompt.parse().unwrap(),
          thread: s.thread().unwrap(),
        })]
      },
    );

    case(
      stuck,
      |_| "force-stop".into(),
      false,
      |s| {
        let run = s.running(s.thread().unwrap()).unwrap();
        vec![Request::Command(Command::EndSession {
          session: s.model.runs()[&run].session.unwrap(),
        })]
      },
    );

    case(
      scene::jobs,
      |s| format!("session-{}/jobs/stop", background(s)),
      false,
      |s| {
        vec![Request::Command(Command::EndSession {
          session: background(s),
        })]
      },
    );
  }

  #[test]
  fn queue_folds() {
    let mut app = TestApp::scene(scene::queued_many);

    let last = app.state().queued(app.state().thread().unwrap())[3].0;

    let last = format!("queued-{last}");

    app
      .says("4 queued")
      .absent(&last)
      .press("queued-more")
      .shown(&last)
      .says("Show fewer");
  }

  #[test]
  fn recall() {
    fn composed(app: &TestApp) -> &str {
      &app.state().composed().text.text
    }

    let mut app = TestApp::scene(|s| {
      scene::queued(s);
      *s.composed_mut() = Draft::default();
    });

    app
      .press("composer")
      .ignores(Key::Down, Mods::default())
      .key(Key::Up);

    assert_eq!(composed(&app), "Then write up the numbers.");

    app.key(Key::Up);

    assert_eq!(composed(&app), "Also cover the empty log.");

    app.key(Key::Down).key(Key::Down);

    assert_eq!(composed(&app), "");

    app
      .key(Key::Up)
      .types(Key::Text("foo".into()), Mods::default())
      .ignores(Key::Up, Mods::default());

    assert_eq!(composed(&app), "Then write up the numbers.foo");
  }

  #[test]
  fn suggestion() {
    const PROMPT: &str = "Now test a log that ends mid-record.";

    fn composed(app: &TestApp) -> &str {
      &app.state().composed().text.text
    }

    #[track_caller]
    fn suggests(app: &TestApp, expected: Option<&str>) {
      assert_eq!(app.state().suggestion().map(|(_, prompt)| prompt), expected);
    }

    for key in [Key::Right, Key::Tab] {
      let mut app = TestApp::scene(scene::suggestion);

      app
        .ignores(key.clone(), Mods::default())
        .press("composer")
        .key(key)
        .types(Key::Text("foo".into()), Mods::default());

      suggests(&app, None);

      assert_eq!(composed(&app), format!("{PROMPT}foo"));
    }

    let mut app = TestApp::scene(scene::suggestion);

    app.press("composer").key(Key::Up);
    suggests(&app, None);

    app.key(Key::Down);
    suggests(&app, Some(PROMPT));

    app.update(|s, _| s.composed_mut().fresh = true);
    suggests(&app, None);

    app.key(Key::Escape);
    suggests(&app, Some(PROMPT));

    app.key(Key::Escape);
    suggests(&app, None);

    app
      .ignores(Key::Escape, Mods::default())
      .ignores(Key::Tab, Mods::default());

    assert_eq!(composed(&app), "");

    let mut app = TestApp::scene(scene::suggestion);

    let thread = app.state().thread().unwrap();

    app
      .press("composer")
      .types(Key::Text("foo".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([Request::Command(Command::Send {
        attachments: Vec::new(),
        harness: Some(HarnessName::default_harness()),
        mode: SendMode::Queue,
        text: "foo".parse().unwrap(),
        thread,
      })]);

    suggests(&app, None);
  }

  #[test]
  fn type_to_focus() {
    fn composed(app: &TestApp) -> &str {
      &app.state().composed().text.text
    }

    let mut app = TestApp::scene(scene::demo);

    app
      .ignores(Key::Text(" ".into()), Mods::default())
      .takes(
        Key::Text("F".into()),
        Mods {
          shift: true,
          ..Mods::default()
        },
      )
      .types(Key::Text("o".into()), Mods::default());

    assert_eq!(composed(&app), "Fo");

    let mut app = TestApp::scene(scene::demo);

    app
      .update(|s, tx| paste(s, &"bar".into(), tx))
      .types(Key::Text("baz".into()), Mods::default());

    assert_eq!(composed(&app), "barbaz");

    let mut app = TestApp::scene(scene::inbox);

    app.ignores(Key::Text("f".into()), Mods::default());

    assert_eq!(composed(&app), "");
  }

  #[test]
  fn edit_queued() {
    let alt = Mods {
      alt: true,
      ..Mods::default()
    };

    let mut app = TestApp::scene(scene::queued);

    let queued = app
      .state()
      .queued(app.state().thread().unwrap())
      .into_iter()
      .map(|(run, _)| run)
      .collect::<Vec<RunId>>();

    let update = |run: RunId, text: &str| Command::EditRun {
      attachments: Vec::new(),
      run,
      text: text.parse().unwrap(),
    };

    let composed = |app: &TestApp| app.state().composed().text.text.clone();

    app
      .update(|s, _| {
        *s.composed_mut() = Draft::default();
        s.composed_mut().review.comments.push(comment("foo"));
      })
      .press("composer")
      .key(Key::Up)
      .takes(Key::Up, alt)
      .says("Editing in the composer")
      .says("Comments wait for the next message")
      .ignores(Key::Up, Mods::default())
      .types(Key::Text(" foo".into()), Mods::default());

    assert_eq!(composed(&app), "Then write up the numbers. foo");

    app
      .key(Key::Escape)
      .absent("editing")
      .types(Key::Text(" bar".into()), Mods::default());

    assert_eq!(composed(&app), "Then write up the numbers. bar");

    app
      .press(format!("queued-{}/edit", queued[0]))
      .press("editing-cancel")
      .absent("editing")
      .press(format!("queued-{}/edit", queued[0]))
      .types(Key::Text(" foo".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .absent("editing")
      .requests([Request::Command(update(
        queued[0],
        "Also cover the empty log. foo",
      ))])
      .types(Key::Text(" baz".into()), Mods::default());

    assert_eq!(composed(&app), "Then write up the numbers. bar baz");

    app
      .reply(update(queued[0], "bar"), Err("baz".into()))
      .error("Message not sent: baz")
      .shown("editing");

    assert_eq!(composed(&app), "bar");

    app
      .press("composer")
      .event(Event::RunCancelled { id: queued[0] })
      .absent("editing")
      .types(Key::Text(" qux".into()), Mods::default());

    let thread = app.state().thread().unwrap();

    app.requests([Request::Command(Command::ViewThread {
      run: queued[0],
      thread,
    })]);

    assert_eq!(
      composed(&app),
      "bar\n\nThen write up the numbers. bar baz qux"
    );

    assert_eq!(app.state().composed().review.comments.len(), 1);
  }

  #[test]
  fn send_key() {
    #[track_caller]
    fn case(
      send_key: SendKey,
      follow_up: FollowUp,
      scene: fn(&mut State),
      mods: Mods,
      composer: &str,
      sent: Option<SendMode>,
    ) {
      let mut app = TestApp::scene(|s| {
        scene(s);
        s.composed_mut().text = TextEdit::default();
        s.preferences.send_key = send_key;
        s.preferences.follow_up = follow_up;
      });

      let expected = sent.map(|mode| {
        Request::Command(Command::Send {
          attachments: Vec::new(),
          harness: Some(app.state().active()),
          mode,
          text: "foo".parse().unwrap(),
          thread: app.state().thread().unwrap(),
        })
      });

      app
        .press("composer")
        .types(Key::Text("foo".into()), Mods::default())
        .types(Key::Enter, mods)
        .requests(expected);

      assert_eq!(app.state().composed().text.text, composer);

      app.types(Key::Text("bar".into()), Mods::default());

      assert_eq!(app.state().composed().text.text, format!("{composer}bar"));
    }

    let cmd = Mods {
      cmd: true,
      ..Mods::default()
    };

    case(
      SendKey::Enter,
      FollowUp::Steer,
      scene::queued,
      Mods::default(),
      "",
      Some(SendMode::Steer),
    );

    case(
      SendKey::Enter,
      FollowUp::Queue,
      scene::queued,
      Mods::default(),
      "",
      Some(SendMode::Queue),
    );

    case(
      SendKey::CommandEnter,
      FollowUp::Steer,
      scene::hero,
      Mods::default(),
      "foo\n",
      None,
    );

    case(
      SendKey::CommandEnter,
      FollowUp::Steer,
      scene::queued,
      cmd,
      "",
      Some(SendMode::Steer),
    );

    case(
      SendKey::CommandEnter,
      FollowUp::Steer,
      scene::queued,
      Mods { shift: true, ..cmd },
      "",
      Some(SendMode::Queue),
    );
  }

  #[test]
  fn steer() {
    let run = RunId::generate();

    let mut app = TestApp::scene(scene::queued);

    let thread = app.state().thread().unwrap();

    app
      .event(Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: run,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: true,
        thread,
      })
      .shown(&format!("run-{run}/waiting"))
      .absent(&format!("queued-{run}"))
      .event(Event::QueuePaused { thread })
      .absent(&format!("run-{run}/waiting"))
      .shown(&format!("queued-{run}"));
  }

  #[test]
  fn narrow() {
    let mut app = TestApp::sized((393.0, 852.0), scene::demo);

    let thread = app.state().recent(Shelf::Active)[1].0;

    app.absent("sidebar").press("show-sidebar");

    assert_eq!(app.state().frame.sheet(), Visibility::Shown);

    app.tap(388.0, 400.0);

    assert_eq!(app.state().frame.sheet(), Visibility::Hidden);

    let (run, _) = app.state().model.last_run(thread).unwrap();

    app
      .press("show-sidebar")
      .press(format!("thread-{thread}"))
      .requests([Request::Command(Command::ViewThread { run, thread })]);

    assert_eq!(
      (app.state().frame.sheet(), app.state().selection),
      (Visibility::Hidden, Selection::Thread(thread)),
    );

    app.command('b');

    assert_eq!(app.state().frame.sheet(), Visibility::Shown);

    assert_eq!(app.state().preferences.sidebar, Visibility::Shown);
  }

  #[test]
  fn sheet_closes_when_the_window_widens() {
    let at = |state: State, width: f32| {
      let mut app = TestApp::sized((width, 852.0), |s| *s = state);

      app.frame();

      mem::replace(&mut app.runtime.state, State::new())
    };

    let mut state = State::new();

    scene::demo(&mut state);

    let mut state = at(state, 393.0);

    state.toggle_sidebar();

    assert_eq!(state.front(), Layer::Sheet);

    let state = at(at(state, 1200.0), 393.0);

    assert_eq!(state.front(), Layer::Page);
  }

  #[test]
  fn terminal() {
    #[track_caller]
    fn case(
      app: &mut TestApp,
      c: char,
      shift: bool,
      ids: &[u32],
      label: &str,
      focused: u32,
    ) {
      app.types(
        Key::Command(c),
        Mods {
          cmd: true,
          shift,
          ..Mods::default()
        },
      );

      let drawer = app.state().drawer().unwrap();

      assert_eq!(
        (
          drawer.ids().as_slice(),
          drawer.group().map(Group::label),
          app.state().terminal,
        ),
        (ids, Some(label), Some(focused)),
      );
    }

    let mut app = TestApp::scene(scene::terminal);

    app.press("terminal-1");

    assert_eq!(app.state().terminal, Some(1));

    case(&mut app, 'd', false, &[1, 2], "Side by side", 2);

    case(&mut app, 'd', true, &[1, 2, 3], "Stacked", 3);

    case(&mut app, 'w', false, &[1, 2], "Stacked", 2);

    case(&mut app, 'n', false, &[1, 2, 4], "Single", 4);

    app.command('j');

    assert_eq!(app.state().drawer().map(Drawer::ids), None);

    app.command('j');

    assert_eq!(app.state().drawer().map(Drawer::ids), Some(vec![1, 2, 4]));

    let mut app = TestApp::scene(scene::terminal_scrollback);

    app.press("terminal-jump-1").absent("terminal-jump-1");

    app.update(|s, _| assert!(!s.terminal_mut(1).unwrap().unseen));
  }

  #[test]
  fn terminal_close() {
    let mut app = TestApp::scene(scene::terminal_close);

    let thread = app.state().thread().unwrap();

    let ask = |s: &mut State, _: &mut Tx| {
      s.dialog =
        Some(Dialog::Confirm(Confirm::CloseTerminal { id: 1, thread }));
    };

    app.shown("close-terminal-dialog").key(Key::Escape);

    assert!(app.state().dialog.is_none());

    for (button, expected) in [
      ("close-terminal-cancel", Some(vec![1])),
      ("close-terminal-confirm", None),
    ] {
      app.update(ask).press(button);

      assert!(app.state().dialog.is_none());

      assert_eq!(app.state().drawer().map(Drawer::ids), expected);
    }

    app
      .update(ask)
      .poll()
      .requests([Request::Command(Command::Machine)]);

    assert!(app.state().dialog.is_none());
  }

  #[test]
  fn fork() {
    let mut app = TestApp::scene(|s| {
      state::tests::turned(s, &[&[]]);
    });

    let thread = app.state().thread().unwrap();

    let (run, _) = app.state().model.last_run(thread).unwrap();

    app
      .press(format!("run-{run}/fork"))
      .requests([Request::Command(Command::ForkThread {
        run: Some(run),
        thread,
      })]);
  }

  #[test]
  fn keyboard_navigation() {
    let mut app = TestApp::scene(|s| {
      scene::demo(s);
      s.preferences.details = Visibility::Hidden;
      s.preferences.grouping = Grouping::Flat;
    });

    let threads = app.state().row_threads();

    let (first, second, last) =
      (threads[0], threads[1], threads[threads.len() - 1]);

    let command = Mods {
      cmd: true,
      ..Mods::default()
    };

    let shifted = Mods {
      shift: true,
      ..command
    };

    let hint = format!("thread-{first}/hint");

    let viewed = [second, first, last]
      .into_iter()
      .filter_map(|thread| {
        let run = app.state().model.unread(thread)?;

        Some(Request::Command(Command::ViewThread { run, thread }))
      })
      .collect::<Vec<Request>>();

    app
      .update(|_, tx| tx.focus(format!("thread-{first}"), true))
      .types(Key::Function(2), Mods::default());

    assert!(app.state().renaming(first, Place::Sidebar).is_some());

    app
      .types(Key::Text("bar".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([Request::Command(Command::RenameThread {
        thread: first,
        title: "bar".into(),
      })])
      .types(Key::Down, Mods::default())
      .types(Key::Enter, Mods::default());

    assert_eq!(app.state().selection, Selection::Thread(second));

    app
      .types(Key::Up, Mods::default())
      .types(Key::Text(" ".into()), Mods::default());

    assert_eq!(app.state().selection, Selection::Thread(first));

    app
      .types(
        Key::Function(10),
        Mods {
          shift: true,
          ..Mods::default()
        },
      )
      .pick("rename");

    assert!(app.state().renaming(first, Place::Sidebar).is_some());

    app
      .key(Key::Escape)
      .update(|_, tx| tx.blur())
      .takes(Key::Function(2), Mods::default());

    assert!(app.state().renaming(first, Place::Header).is_some());

    app
      .key(Key::Escape)
      .update(|s, _| s.select(Selection::Inbox))
      .takes(Key::Command('['), command);

    assert_eq!(app.state().selection, Selection::Thread(first));

    app
      .takes(Key::Command(']'), command)
      .ignores(Key::Command(']'), command);

    assert_eq!(app.state().selection, Selection::Inbox);

    app.takes(Key::Command('}'), shifted);

    assert_eq!(app.state().selection, Selection::Thread(first));

    app
      .ignores(Key::Command(']'), command)
      .takes(Key::Command('{'), shifted);

    assert_eq!(app.state().selection, Selection::Thread(last));

    app
      .update(|s, tx| s.hold(command, tx))
      .update(|s, tx| {
        s.poll(tx.clock() + 0.1, tx);
      })
      .absent(&hint)
      .update(|s, tx| {
        s.poll(tx.clock() + 0.2, tx);
      })
      .shown(&hint)
      .update(|s, tx| s.hold(shifted, tx))
      .absent(&hint)
      .requests(viewed);
  }

  #[test]
  fn snooze() {
    let mut app = TestApp::scene(|s| {
      scene::demo(s);

      s.clock = WallClock {
        now: || {
          i64::from("2026-12-16T10:00:00-05:00".parse::<Timestamp>().unwrap())
        },
        offset: |_| -5 * 3600,
      };
    });

    let (thread, _) = app.state().recent(Shelf::Active)[0];

    let edit = |app: &mut TestApp, date: &str| {
      let date = TextEdit::new(date);

      app.update(|s, _| match &mut s.dialog {
        Some(Dialog::Snooze(form)) => form.date = date,
        _ => panic!("no snooze dialog"),
      });
    };

    app
      .secondary(format!("thread-{thread}"))
      .pick("snooze-custom")
      .says("Wakes Wednesday, December 16 at 11:00 AM");

    edit(&mut app, "foo");

    app
      .types(Key::Enter, Mods::default())
      .requests([])
      .says(SnoozeForm::ERROR);

    edit(&mut app, "2999-01-01");

    app
      .types(Key::Enter, Mods::default())
      .requests([Request::Command(Command::SnoozeThread {
        thread,
        until: Some("2999-01-01T11:00:00-05:00".parse().unwrap()),
      })]);

    assert!(app.state().dialog.is_none());
  }

  #[test]
  fn multi_select() {
    let mut app = TestApp::scene(|s| {
      scene::demo(s);
      s.preferences.grouping = Grouping::Flat;
      s.select(Selection::Thread(s.row_threads()[0]));
    });

    let threads = app.state().row_threads();

    let open = app.state().thread().unwrap();

    let row = |index: usize| format!("thread-{}", threads[index]);

    let hold = |app: &mut TestApp, mods: Mods| {
      app
        .runtime
        .physical_input(rune::PhysicalInput::Modifiers(mods));
    };

    assert_eq!(open, threads[0]);

    hold(&mut app, Mods::CMD);

    app.press(row(2)).shown("bulk-bar").says("2 selected");

    assert_eq!(app.state().picked(), [threads[0], threads[2]]);

    hold(&mut app, Mods::SHIFT);

    app.press(row(4));

    assert_eq!(
      app.state().picked(),
      [threads[0], threads[2], threads[3], threads[4]]
    );

    hold(&mut app, Mods::NONE);

    app.key(Key::Escape).absent("bulk-bar");

    assert_eq!(app.state().selection, Selection::Thread(open));

    app
      .update(|_, tx| tx.focus(row(1), true))
      .types(Key::Down, Mods::SHIFT)
      .types(Key::Down, Mods::SHIFT)
      .types(Key::Up, Mods::SHIFT);

    assert_eq!(app.state().picked(), [threads[1], threads[2]]);

    app
      .types(Key::Function(10), Mods::SHIFT)
      .menu(&[
        "Pin (2)",
        "Snooze (2)",
        "Settle (2)",
        "-",
        "Archive (2)",
        "Delete (2)…",
      ])
      .pick("delete")
      .shown("delete-dialog")
      .says("Delete 2 threads?")
      .press("delete-confirm")
      .requests(
        [threads[1], threads[2]]
          .map(|thread| Request::Command(Command::DeleteThread { thread })),
      )
      .absent("bulk-bar");
  }

  #[test]
  fn thread_menu() {
    let mut app = TestApp::scene(scene::demo);

    let (thread, _) = app.state().recent(Shelf::Active)[0];

    let pin =
      |pinned: bool| Request::Command(Command::PinThread { pinned, thread });

    app
      .update(|s, _| s.select(Selection::Thread(thread)))
      .takes(
        Key::Command('p'),
        Mods {
          cmd: true,
          shift: true,
          ..Mods::default()
        },
      )
      .requests([pin(true)])
      .secondary(format!("thread-{thread}"))
      .pick("pin")
      .requests([pin(true)])
      .secondary(format!("thread-{thread}"))
      .menu(&[
        "Pin",
        "Snooze",
        "Settle",
        "Mark unread",
        "-",
        "Rename…",
        "-",
        "Copy link",
        "Copy other",
        "-",
        "Archive",
        "Delete…",
      ])
      .pick("rename");

    assert!(app.state().renaming(thread, Place::Sidebar).is_some());

    app.key(Key::Escape);

    assert!(app.state().renaming.is_none());

    let (x, y) = app.runtime.find(&format!("thread-{thread}")).unwrap();

    app
      .tap(x, y)
      .tap(x, y)
      .types(Key::Text("bar".into()), Mods::default())
      .types(Key::Enter, Mods::default())
      .requests([Request::Command(Command::RenameThread {
        thread,
        title: "bar".into(),
      })]);

    assert!(app.state().renaming.is_none());

    app
      .press("crumb-title")
      .menu(&[
        "Find in thread",
        "New thread on mikage/tidy-error-types",
        "Fork from last response",
        "Pin thread",
        "Snooze thread",
        "Settle thread",
        "-",
        "Rename thread",
        "Mark unread",
        "-",
        "Copy link",
        "Copy other",
        "-",
        "Archive thread",
        "Delete",
      ])
      .pick("rename");

    assert!(app.state().renaming(thread, Place::Header).is_some());

    app.key(Key::Enter);

    assert!(app.state().renaming.is_none());

    app.press("crumb-title").pick("find");

    assert!(app.state().find().is_some());

    let run = app.state().model.threads()[&thread].viewed.unwrap();

    app
      .press("crumb-title")
      .pick("unread")
      .requests([Request::Command(Command::MarkUnread { thread })])
      .event(Event::ThreadUnread { id: thread })
      .requests([])
      .update(|s, _| s.select(Selection::Inbox))
      .update(|s, _| s.select(Selection::Thread(thread)))
      .requests([Request::Command(Command::ViewThread { run, thread })])
      .event(Event::ThreadViewed { run, thread });

    app.press("crumb-title").pick("branch-off");

    let project = app.state().model.threads()[&thread].project;

    assert_eq!(
      (app.state().selection, app.state().placement(project),),
      (
        Selection::Project(project),
        Placement::Worktree {
          base: Some("mikage/tidy-error-types".into()),
        },
      ),
    );

    app
      .secondary(format!("thread-{thread}"))
      .pick("delete")
      .shown("delete-dialog")
      .event(Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: RunId::generate(),
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread,
      })
      .press("delete-confirm")
      .requests([]);
  }

  #[test]
  fn links() {
    #[track_caller]
    fn case(app: &TestApp, selection: Selection, text: &str) {
      assert_eq!(
        (
          app.state().selection,
          app.state().composed().text.text.as_str()
        ),
        (selection, text),
      );
    }

    let mut app = TestApp::scene(scene::demo);

    let (thread, _) = app.state().recent(Shelf::Active)[1];

    let project = app.project("mikage");

    app
      .update(|s, tx| {
        s.open_link("mikage://new?prompt=foo&project=mikage", tx);
      })
      .says("Prompt added from a link. Read it before you send.");

    case(&app, Selection::Project(project), "foo");

    app
      .update(|s, tx| s.open_link("mikage://new?prompt=bar%E2%80%8B", tx))
      .says(
        "There is already a draft here. Replace it with the linked prompt?",
      );

    case(&app, Selection::Project(project), "foo");

    app.press("linked-replace").says(
      "Prompt added from a link. It had 1 hidden character, which mikage \
       removed: it may be malicious. Read it before you send.",
    );

    case(&app, Selection::Project(project), "bar");

    app
      .update(|s, tx| s.open_link("mikage://new?prompt=baz&project=qux", tx))
      .error("Could not open the link: mikage has no project named `qux`")
      .update(|s, tx| s.open_link("mikage://settings", tx))
      .error("Could not open the link: unknown link `settings`")
      .requests([]);

    case(&app, Selection::Project(project), "bar");

    app.update(|s, tx| {
      s.connection = Connection::Pending;
      s.open_link(&format!("mikage://threads/{thread}"), tx);
    });

    case(&app, Selection::Project(project), "bar");

    app
      .message(Message::Connected(Arc::new(Recorder::default())))
      .absent("linked");

    case(&app, Selection::Thread(thread), "");
  }

  #[test]
  fn settle() {
    let mut app = TestApp::scene(scene::settled);

    let (thread, _) = app.state().recent(Shelf::Active)[0];

    app
      .press(format!("settle-{thread}"))
      .requests([Request::Command(Command::CloseThread { thread })]);

    let (thread, _) = app.state().recent(Shelf::Settled)[0];

    let reopen = || [Request::Command(Command::ReopenThread { thread })];

    app
      .update(|s, _| s.select(Selection::Thread(thread)))
      .takes(
        Key::Command('s'),
        Mods {
          cmd: true,
          shift: true,
          ..Mods::default()
        },
      )
      .requests(reopen())
      .press(format!("unsettle-{thread}"))
      .requests(reopen())
      .secondary(format!("thread-{thread}"))
      .menu(&[
        "Un-settle",
        "Mark unread",
        "-",
        "Rename…",
        "-",
        "Copy link",
        "Copy other",
        "-",
        "Archive",
        "Delete…",
      ])
      .pick("unsettle")
      .requests(reopen());
  }

  #[test]
  fn cleanup() {
    let mut app = TestApp::sized((1100.0, 1400.0), scene::demo);

    let unchanged = mikage_protocol::Change {
      key: SettingKey::DeleteUnchanged,
      scope: mikage_protocol::Scope::Global,
      value: Some(SettingValue::Bool(true)),
    };

    app
      .press("settings")
      .press("settings-worktrees")
      .press("worktree.delete-unchanged")
      .requests([Request::Command(Command::ConfigureSettings {
        changes: vec![unchanged.clone()],
      })])
      .event(unchanged.into())
      .press("cleanup-now")
      .requests([Request::Command(Command::Cleanup)])
      .event(Event::CleanupStarted {
        entries: Vec::new(),
        id: CleanupId::generate(),
        threads: Vec::new(),
      })
      .says("0 removed, 0 kept");
  }

  #[test]
  fn fold() {
    let mut app = TestApp::scene(scene::demo);

    let run = app
      .state()
      .model
      .runs()
      .iter()
      .find(|(_, run)| run.prompt.starts_with("Port the sidebar"))
      .map(|(id, _)| *id)
      .unwrap();

    let y = |app: &TestApp, key: &str| {
      let key = format!("run-{run}/{key}");

      app
        .runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_ref() == Some(&key))
        .map(|element| element.target[1])
    };

    let paths = |app: &TestApp| {
      let key = format!("run-{run}/message-7");

      app
        .runtime
        .elements()
        .into_iter()
        .filter(|element| element.key.as_ref() == Some(&key))
        .map(|element| element.path)
        .collect::<Vec<String>>()
    };

    assert_eq!(y(&app, "message-4"), None);

    let reply = paths(&app);

    assert_eq!(reply.len(), 1);

    app.update(|s, _| s.toggle(&format!("run-{run}/fold")));

    assert_eq!(paths(&app), reply);

    let [before, inside, after, rule, answer] =
      ["steps-0", "message-4", "steps-5", "rule", "message-7"]
        .map(|key| y(&app, key).unwrap());

    assert!(before < inside && inside < after && after < rule && rule < answer);
  }

  #[test]
  fn find() {
    let mut state = State::new();

    scene::demo(&mut state);

    let thread = state.thread().unwrap();

    let run = |state: &State, prompt: &str| {
      state
        .model
        .runs()
        .iter()
        .find(|(_, run)| run.thread == thread && run.prompt.starts_with(prompt))
        .map(|(id, _)| *id)
        .unwrap()
    };

    let folded = run(&state, "Port the sidebar");

    let running = state.model.running(thread).map(|(id, _)| id).unwrap();

    let call = |kind: ToolKind, input: &str, output: &str| Item::ToolCall {
      detail: ToolDetail {
        content: vec![ToolContent::Text {
          text: output.into(),
        }],
        input: Some(input.into()),
        kind,
        locations: Vec::new(),
      },
      id: format!("{kind:?}"),
      status: ToolCallStatus::Completed,
      title: "bar".into(),
    };

    let output = (2..=14)
      .map(|n| n.to_string())
      .fold("foo".to_owned(), |output, line| format!("{output}\n{line}"));

    state.streams.insert(
      running,
      vec![
        Item::Thought {
          text: " foo ".into(),
        },
        call(ToolKind::Execute, r#"{"command":"foo"}"#, &output),
        call(ToolKind::Read, r#"{"file_path":"bar"}"#, "baz"),
        Item::Message {
          text: "**fo**o".into(),
        },
      ]
      .into(),
    );

    let mut app = TestApp::scene(|s| *s = state);

    app.command('f');

    let search = |app: &mut TestApp, query: &str| {
      app.update(|s, tx| {
        s.find_mut().unwrap().query = TextEdit::new(query);
        s.search(tx);
      });
    };

    let current =
      |app: &TestApp| app.state().find().unwrap().current.clone().unwrap().site;

    let status = |app: &TestApp| {
      app
        .runtime
        .elements()
        .into_iter()
        .find(|element| {
          element.role == "status" && element.path.contains("find")
        })
        .and_then(|element| element.label)
    };

    search(&mut app, "foo");

    let spot = |site: String, index: usize| Spot { index, site };

    let r = format!("run-{running}");

    assert_eq!(
      app.state().hits(),
      [
        Hit {
          opens: vec![format!("{r}/thought-0")],
          spot: spot(format!("{r}/thought-0"), 0),
        },
        Hit {
          opens: vec![format!("{r}/summary-1"), format!("{r}/tool-1")],
          spot: spot(format!("{r}/tool-1/command"), 0),
        },
        Hit {
          opens: vec![
            format!("{r}/summary-1"),
            format!("{r}/tool-1"),
            format!("{r}/tool-1/all"),
          ],
          spot: spot(format!("{r}/tool-1/output"), 0),
        },
        Hit {
          opens: Vec::new(),
          spot: spot(format!("{r}/message-3"), 0),
        },
      ],
    );

    assert_eq!(status(&app).as_deref(), Some("1 of 4"));

    assert!(app.state().expanded.contains(&format!("{r}/thought-0")));

    app.shown(Find::CURRENT);

    app.command('g');

    app.command('g');

    assert_eq!(current(&app), format!("{r}/tool-1/output"));

    assert_eq!(status(&app).as_deref(), Some("3 of 4"));

    assert!(app.state().expanded.contains(&format!("{r}/tool-1/all")));

    app.shown(Find::CURRENT);

    app.takes(
      Key::Command('g'),
      Mods {
        cmd: true,
        shift: true,
        ..Mods::default()
      },
    );

    assert_eq!(current(&app), format!("{r}/tool-1/command"));

    app.update(|s, tx| {
      s.seek(true, tx);
      s.seek(true, tx);
      s.seek(true, tx);
    });

    assert_eq!(current(&app), format!("{r}/thought-0"));

    app.update(|s, tx| s.seek(false, tx));

    assert_eq!(current(&app), format!("{r}/message-3"));

    app.shown(Find::CURRENT);

    let f = format!("run-{folded}");

    search(&mut app, "own glyphs");

    assert_eq!(
      app.state().hits(),
      [Hit {
        opens: Vec::new(),
        spot: spot(format!("{f}/prompt"), 0),
      }],
    );

    search(&mut app, "hand-rolled");

    assert_eq!(
      app.state().hits(),
      [Hit {
        opens: vec![
          format!("{f}/fold"),
          format!("{f}/group-0"),
          format!("{f}/thought-0"),
        ],
        spot: spot(format!("{f}/thought-0"), 0),
      }],
    );

    assert!(app.state().expanded.contains(&format!("{f}/fold")));

    app.runtime.frame(1.0);

    app.in_view("transcript", Find::CURRENT);

    search(&mut app, "qux");

    assert_eq!(status(&app).as_deref(), Some("No matches"));

    app.key(Key::Escape);

    assert!(app.state().find().is_none());

    app.absent(Find::CURRENT);

    app.ignores(
      Key::Command('g'),
      Mods {
        cmd: true,
        ..Mods::default()
      },
    );

    let mut app = TestApp::scene(scene::reading);

    let thread = app.state().thread().unwrap();

    let run = app.state().model.runs_of(thread).next().unwrap().0;

    let more = format!("run-{run}/more");

    app
      .command('f')
      .types(Key::Text("next week".into()), Mods::default());

    assert_eq!(
      app.state().hits(),
      [Hit {
        opens: vec![more.clone()],
        spot: Spot {
          index: 0,
          site: format!("run-{run}/prompt"),
        },
      }],
    );

    assert!(app.state().expanded.contains(&more));
  }

  #[test]
  fn prompt_fold_holds_its_place() {
    fn top(app: &TestApp, key: &str) -> f32 {
      app
        .runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap()
        .rect[1]
    }

    let mut app = TestApp::sized((1200.0, 1150.0), scene::reading);

    let thread = app.state().thread().unwrap();

    let run = app.state().model.runs_of(thread).next().unwrap().0;

    let turn = format!("run-{run}");

    let before = top(&app, &turn);

    app.press(format!("{turn}/more")).frame();

    assert_eq!(top(&app, &turn), before);
  }

  #[test]
  fn cite() {
    let mut app = TestApp::scene(scene::reply_image);

    let thread = app.state().thread().unwrap();

    let run = app.state().model.runs_of(thread).next().unwrap().0;

    app.absent("cite");

    app
      .update(|_, tx| tx.select_all_text(format!("run-{run}/message-0")))
      .frame();

    let (x, y) = app.runtime.find("cite").unwrap();

    app.runtime.pointer_down(x, y);

    app.frame();

    app.runtime.pointer_up(x, y);

    app.frame().absent("cite");

    assert_eq!(
      app.state().composed().text.text,
      indoc! {"
        > Here is the icon at 512 pixels:
        >
        > The app icon
        >
        > It keeps the ghost centred on a dark square.

      "},
    );

    assert_eq!(app.runtime.selected_text(), None);
  }

  #[test]
  fn window_title() {
    #[track_caller]
    fn case(app: &TestApp, expected: &str) {
      assert_eq!(app.state().title(), expected);
    }

    let mut app = TestApp::scene(scene::demo);

    app.poll().requests([Request::Command(Command::Machine)]);

    assert_eq!(
      app.runtime.window_title(),
      Some("mikage / Port sidebar to SplitView"),
    );

    case(app.press("inbox"), "Inbox");

    case(app.press("automations"), "Scheduled");

    case(app.press("new-thread"), "mikage");
  }

  #[test]
  fn terminal_chat() {
    let mut app = TestApp::scene(scene::shell);

    let thread = app.state().thread().unwrap();

    let run = app.state().model.runs_of(thread).next().unwrap().0;

    app.press(format!("run-{run}/message-0/code-0/run")).frame();

    assert_eq!(app.state().terminal, Some(1));

    app.update(|s, _| {
      s.terminal_mut(1).unwrap().selection = Some(Region {
        anchor: Point { col: 0, line: 0 },
        head: Point { col: 99, line: 0 },
      });
    });

    app
      .secondary("terminal-1")
      .menu(&["Add to chat", "Copy", "Paste", "-", "Clear"])
      .pick("chat");

    assert_eq!(
      app.state().composed().text.text,
      indoc! {"
        ```
        run-the-checks % just check
        ```

      "},
    );
  }

  #[test]
  fn terminal_find() {
    #[track_caller]
    fn case(app: &TestApp, line: usize) {
      assert_eq!(
        (
          app
            .state()
            .hits()
            .into_iter()
            .map(|hit| hit.spot.site)
            .collect::<Vec<String>>(),
          app.state().find().unwrap().current.clone(),
        ),
        (
          vec!["terminal-1/9".into(), "terminal-1/10".into()],
          Some(Spot {
            index: 0,
            site: format!("terminal-1/{line}"),
          }),
        ),
      );
    }

    let mut app = TestApp::scene(scene::terminal);

    app
      .press("terminal-1")
      .command('f')
      .shown("find")
      .absent("terminal-toolbar")
      .types(Key::Text("reconnect".into()), Mods::default())
      .shown(Find::CURRENT);

    case(&app, 10);

    app.types(Key::Enter, Mods::default());

    case(&app, 9);

    app
      .types(Key::Escape, Mods::default())
      .absent("find")
      .shown("terminal-toolbar");

    assert_eq!(app.state().terminal, Some(1));
  }

  #[test]
  fn tool_detail() {
    let mut state = State::new();

    scene::demo(&mut state);

    let thread = state.thread().unwrap();

    let run = state.model.running(thread).map(|(id, _)| id).unwrap();

    let call =
      |kind: ToolKind, status: ToolCallStatus, input: &str, output: &str| {
        Item::ToolCall {
          detail: ToolDetail {
            content: vec![ToolContent::Text {
              text: output.into(),
            }],
            input: Some(input.into()),
            kind,
            locations: Vec::new(),
          },
          id: format!("{kind:?}"),
          status,
          title: "foo".into(),
        }
      };

    let message = || Item::Message { text: "bar".into() };

    let lines = |range: std::ops::RangeInclusive<usize>| {
      range
        .map(|n| n.to_string())
        .collect::<Vec<String>>()
        .join("\n")
    };

    state.streams.insert(
      run,
      vec![
        call(
          ToolKind::Execute,
          ToolCallStatus::Failed,
          r#"{"command":"foo"}"#,
          "```console\nExit code 2\nbar\n```",
        ),
        call(
          ToolKind::Read,
          ToolCallStatus::Completed,
          r#"{"file_path":"foo.rs","limit":2,"offset":3}"#,
          "bar",
        ),
        call(
          ToolKind::Search,
          ToolCallStatus::Completed,
          r#"{"path":"bar","pattern":"foo"}"#,
          "baz",
        ),
        message(),
        call(
          ToolKind::Fetch,
          ToolCallStatus::Completed,
          r#"{"url":"https://foo"}"#,
          "bar",
        ),
        message(),
        call(
          ToolKind::Other,
          ToolCallStatus::Completed,
          r#"{ "foo": 1 }"#,
          "bar",
        ),
        message(),
        call(
          ToolKind::Execute,
          ToolCallStatus::InProgress,
          r#"{"command":"bar"}"#,
          &lines(1..=14),
        ),
        Item::ToolCall {
          detail: ToolDetail::default(),
          id: "baz".into(),
          status: ToolCallStatus::Completed,
          title: "baz".into(),
        },
      ]
      .into(),
    );

    let mut app = TestApp::scene(|s| *s = state);

    let texts = |app: &TestApp, index: usize| {
      app.texts(&format!("#!run-{run}%2Ftool-{index}%2Fdetail"))
    };

    let detail = |app: &mut TestApp, index: usize| {
      app.press(format!("run-{run}/tool-{index}"));
      texts(app, index)
    };

    assert_eq!(texts(&app, 0), Vec::<String>::new());

    let typed = |app: &mut TestApp, key: Key| {
      app.update(|_, tx| tx.focus(format!("run-{run}/tool-0"), true));

      app.types(key, Mods::default());

      app.state().expanded.contains(&format!("run-{run}/tool-0"))
    };

    assert!(typed(&mut app, Key::Enter));

    assert!(!typed(&mut app, Key::Text(" ".into())));

    assert_eq!(
      detail(&mut app, 0),
      ["$", "foo", "exit 2", "Exit code 2\nbar"],
    );

    app.press(format!("run-{run}/summary-1"));

    assert_eq!(detail(&mut app, 1), ["foo.rs:3-4", "bar"]);

    assert_eq!(detail(&mut app, 2), ["foo in bar", "baz"]);

    assert_eq!(detail(&mut app, 4), ["https://foo", "bar"]);

    assert_eq!(detail(&mut app, 6), [r#"{"foo":1}"#, "bar"]);

    assert_eq!(
      detail(&mut app, 8),
      ["$", "bar", &lines(3..=14), "Show all 14 lines"],
    );

    app.press(format!("run-{run}/tool-8/all"));

    app.update(|s, _| {
      s.streams
        .get_mut(&run)
        .unwrap()
        .push(AgentEvent::ToolCallUpdate {
          detail: ToolDetail {
            content: vec![ToolContent::Text {
              text: lines(1..=15),
            }],
            ..ToolDetail::default()
          },
          id: "Execute".into(),
          status: None,
          title: None,
        });
    });

    assert_eq!(texts(&app, 8), ["$", "bar", &lines(1..=15), "Show less"],);

    assert_eq!(detail(&mut app, 9), Vec::<String>::new());
  }

  #[test]
  fn review() {
    fn number(app: &TestApp, row: &str) -> (f32, f32) {
      let [x, y, width, height] = app
        .runtime
        .elements()
        .into_iter()
        .find(|element| element.path.ends_with(&format!("{row}/gutter/nn")))
        .unwrap()
        .rect;

      (x + width / 2.0, y + height / 2.0)
    }

    fn patch(added: &str, count: u64) -> FileDiff {
      FileDiff {
        additions: count,
        deletions: 0,
        patch: format!(
          "diff --git a/foo b/foo\n@@ -1 +1,{} @@\n{added} bar\n",
          count + 1,
        ),
        path: "foo".into(),
        truncated: false,
      }
    }

    let mut app = TestApp::scene(|s| {
      scene::demo(s);

      let thread = s.thread().unwrap();

      s.diff
        .show(thread, Scope::Changes, &[patch("+baz\n+qux\n", 2)]);

      s.diff.toggle_all();

      s.preferences.inspector = Visibility::Shown;
    });

    let thread = app.state().thread().unwrap();

    let types = |app: &mut TestApp, text: &str| {
      app.types(Key::Text(text.into()), Mods::default());
    };

    let submit = Mods {
      cmd: true,
      ..Mods::default()
    };

    let (x, y) = number(&app, "df0.n1");

    app.tap(x, y).frame();

    app.types(Key::Enter, submit).shown("review-box");

    types(&mut app, "f");

    app.update(|s, _| {
      s.diff.show(thread, Scope::Changes, &[]);
      s.settle_review();
    });

    app.frame();

    types(&mut app, "o");

    app.update(|s, _| {
      let files = [patch("+quux\n+baz\n+qux\n", 3)];

      s.diff.show(thread, Scope::Changes, &files);
      s.settle_review();
    });

    app.frame();

    types(&mut app, "o");

    let (x, y) = number(&app, "df0.n3");

    app.tap(x, y).frame().types(Key::Enter, submit);

    app.absent("review-box");

    let id = app.state().review(thread).comments[0].id;

    assert_eq!(
      app.texts(&format!("attachments/comment-{id}")),
      ["foo", "L2"],
    );

    let text = indoc! {"
      Review comment on `foo`, L2:

      ```diff
      +baz
      ```

      foo"};

    let harness = app.state().active();

    app
      .press("composer")
      .types(Key::Enter, Mods::default())
      .requests([Request::Command(Command::Send {
        attachments: Vec::new(),
        harness: Some(harness),
        mode: SendMode::Steer,
        text: text.parse().unwrap(),
        thread,
      })])
      .absent("attachments");
  }

  #[test]
  fn scroll() {
    fn typed(app: &mut TestApp, key: Key) -> (f64, bool) {
      app.types(key, Mods::default());

      app.runtime.frame(1.0);
      app.runtime.frame(1.0);

      (
        app.runtime.scroll_offset_f64("transcript").unwrap().1,
        app.runtime.find("scroll-end").is_some(),
      )
    }

    let mut app = TestApp::scene(|s| {
      scene::reading(s);

      let (run, _) = s.model.runs_of(s.thread().unwrap()).next().unwrap();

      s.expanded.insert(format!("run-{run}/more"));
    });

    app.press("composer");

    let max = app.runtime.scroll_max_f64("transcript").unwrap().1;

    assert!(max > 0.0);

    assert_eq!(typed(&mut app, Key::Home), (0.0, true));

    let (down, _) = typed(&mut app, Key::PageDown);

    assert!(0.0 < down && down < max, "{down}");

    assert_eq!(typed(&mut app, Key::End), (max, false));

    let (up, shown) = typed(&mut app, Key::PageUp);

    assert!(0.0 < up && up < max && shown, "{up}");

    let (x, y) = app.runtime.find("scroll-end").unwrap();

    app.tap(x, y);

    app.runtime.frame(1.0);

    assert_eq!(app.runtime.scroll_offset_f64("transcript").unwrap().1, max,);

    app.command('f').update(|_, tx| tx.focus("find", true));

    assert_eq!(typed(&mut app, Key::Home), (max, false));
  }

  #[test]
  fn turns() {
    #[track_caller]
    fn case(
      app: &mut TestApp,
      expected: RunId,
      previous: bool,
      next: bool,
    ) -> f64 {
      app.runtime.frame(1.0);

      let state = app.state();

      assert_eq!(component::minimap::turn(state), Some(expected));

      assert_eq!(
        [Action::PreviousTurn, Action::NextTurn]
          .map(|action| action.available(state.thread(), state)),
        [previous, next],
      );

      app.runtime.scroll_offset_f64("transcript").unwrap().1
    }

    fn step(app: &mut TestApp, action: Action) {
      app.update(|s, tx| assert!(action.perform(s.thread(), s, tx)));
    }

    let mut app = TestApp::scene(scene::minimap);

    let state = app.state();

    let turns = state
      .model
      .runs_of(state.thread().unwrap())
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>();

    let last = turns.len() - 1;

    let end = case(&mut app, turns[last], true, false);

    step(&mut app, Action::PreviousTurn);

    case(&mut app, turns[last - 1], true, true);

    step(&mut app, Action::NextTurn);

    assert_eq!(case(&mut app, turns[last], true, false), end);

    app.press(format!("turn-{}", turns[1]));

    let second = case(&mut app, turns[1], true, true);

    assert!(0.0 < second && second < end, "{second}");

    step(&mut app, Action::PreviousTurn);

    assert_eq!(case(&mut app, turns[0], false, true), 0.0);
  }

  #[test]
  fn usage() {
    let mut app = TestApp::scene(|s| {
      scene::usage(s);
      s.modal = None;
    });

    let shifted = Mods {
      cmd: true,
      shift: true,
      ..Mods::default()
    };

    app.command('u');

    assert_eq!(app.state().modal, Some(Modal::Usage(UsageView::default())),);

    app
      .ignores(Key::Command('1'), shifted)
      .key(Key::Text("t".into()))
      .takes(Key::Command('1'), shifted)
      .key(Key::Text("l".into()))
      .update(|s, _| s.usage_mut().unwrap().filter = Visibility::Shown)
      .key(Key::Escape);

    assert_eq!(
      app.state().modal,
      Some(Modal::Usage(UsageView {
        metric: Metric::Tokens,
        period: Period::Day,
        ..UsageView::default()
      })),
    );

    app.key(Key::Escape);

    assert_eq!(app.state().modal, None);

    app
      .press("usage")
      .press("usage-providers")
      .press("usage-provider-codex");

    assert_eq!(
      app.state().modal,
      Some(Modal::Usage(UsageView {
        filter: Visibility::Shown,
        hidden: ["codex".parse().unwrap()].into(),
        ..UsageView::default()
      })),
    );

    app.press("usage-providers-scrim").press("usage-close");

    assert_eq!(app.state().modal, None);
  }

  #[test]
  fn viewer() {
    let mut app = TestApp::scene(|s| {
      scene::attachments(s);
      s.thumbnails = Thumbnails::new(Arc::new(|| {}));
    });

    let (run, image) = app
      .state()
      .model
      .runs()
      .iter()
      .find_map(|(id, run)| Some((*id, run.attachments.first()?.clone())))
      .unwrap();

    app.press(format!("run-{run}/attachment-0"));

    assert_eq!(
      app.state().modal,
      Some(Modal::Viewer(Viewer {
        index: 0,
        items: vec![image.clone()],
        player: None,
      })),
    );

    app.press("viewer-close");

    assert_eq!(app.state().modal, None);

    let items = vec![image, "/foo.png".parse::<Attachment>().unwrap()];

    app.update(|s, _| s.open_viewer(items.clone(), 0));

    for (key, index) in [(Key::Right, 1), (Key::Right, 0), (Key::Left, 1)] {
      app.key(key);

      assert_eq!(
        app.state().modal,
        Some(Modal::Viewer(Viewer {
          index,
          items: items.clone(),
          player: None,
        })),
      );
    }

    app.key(Key::Escape);

    assert_eq!(app.state().modal, None);
  }

  #[test]
  fn welcome() {
    let mut app = TestApp::sized((1100.0, 900.0), scene::welcome);

    assert_eq!(
      app.texts("agents-summary"),
      ["You're set.", " 2 agents ready."],
    );

    app
      .says("Point me at a folder.")
      .absent("agent-pi")
      .press("agents-more")
      .says("`pi` is not on your PATH")
      .press("agent-codex-sign-in")
      .requests([Request::Command(Command::SignIn {
        harness: "codex".parse().unwrap(),
        method: "browser".into(),
      })])
      .press("welcome-source-2")
      .shown("add-project-confirm")
      .event(Event::ProjectCreated {
        id: ProjectId::generate(),
        name: "foo".into(),
        root: "/foo".into(),
      })
      .absent("agents");
  }

  #[test]
  fn zoom() {
    let mut app = TestApp::scene(scene::demo);

    app
      .shown("sidebar")
      .command('=')
      .command('=')
      .command('=')
      .absent("sidebar");

    assert_eq!(app.state().preferences.text_size, TextSize::Largest);

    app.command('-');

    assert_eq!(app.state().preferences.text_size, TextSize::Larger);

    app.command('0').shown("sidebar");

    assert_eq!(app.state().preferences.text_size, TextSize::Medium);
  }
}

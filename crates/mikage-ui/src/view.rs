use super::*;

const DETAILED: f32 = 996.0;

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
      .child(transcript::transcript(s, theme, thread, now))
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
      .children(finder::finder(s, theme).map(|bar| {
        bar.pin(None, Some(space::SPACE_3), Some(space::SPACE_3), None)
      }));
  }

  match s.hero() {
    Some(project) => empty_state::hero(s, theme, project, now),
    None => empty_state::no_projects(theme),
  }
}

fn chord(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  let Some(chord) = Chord::of(event) else {
    return false;
  };

  let action = Action::of(chord);

  if s.modal.is_some()
    && action.is_none_or(|action| action.spec().area != Area::General)
  {
    return false;
  }

  if let Some(action) = action {
    return action.perform(s.thread(), s, tx);
  }

  let mods = event.mods;

  match (chord.key, mods.alt, mods.shift) {
    (digit @ '1'..='9', false, false) => s
      .numbered(digit.to_digit(10).unwrap() as usize - 1)
      .is_some_and(|thread| {
        s.select(Selection::Thread(thread));
        true
      }),
    ('g', false, shift) if mods.cmd && s.find.is_some() => {
      s.seek(!shift, tx);
      true
    }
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

fn escape(s: &mut State, now: i64) -> bool {
  match s.front() {
    Layer::Dialog | Layer::Modal | Layer::Palette => return false,
    Layer::Inspector => {
      if s.diff.maximized {
        s.diff.maximized = false;
      } else {
        s.preferences.inspector = Visibility::Hidden;
      }
      return true;
    }
    Layer::Page => {}
    Layer::Picker | Layer::Popover => {
      if s.popover.take().is_none() {
        s.put_away_commit();
      }
      return true;
    }
    Layer::Sheet => {
      s.frame = s.frame.put_away();
      return true;
    }
  }

  if s.find.is_some() {
    s.close_find();
    return true;
  }

  if !s.composed().text.text.trim().is_empty() {
    return false;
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
    (Key::Command('k'), true) => {
      s.palette = None;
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
        s.choose(*entry, tx);
      }
      true
    }
    _ => false,
  }
}

pub(crate) fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  match s.front() {
    Layer::Dialog => event.key == Key::Escape && s.dialog.take().is_some(),
    Layer::Modal => modal(s, event, tx),
    Layer::Palette if event.mods.alt || event.mods.shift => chord(s, event, tx),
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
        s.commit_rename();
        return true;
      }
      Key::Escape => {
        s.renaming = None;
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

  if tx.focus_within("terminal-drawer")
    && (!mods.cmd || terminals::chord(event))
  {
    return false;
  }

  if event.key == Key::Enter
    && s.preferences.send_key.alternates(mods)
    && tx.text_focused()
    && tx.focus_within("composer")
    && s.thread().and_then(|thread| s.running(thread)).is_some()
  {
    s.submit(true);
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

  if matches!(event.key, Key::Command(_)) {
    return chord(s, event, tx);
  }

  if mods.alt || mods.shift {
    return false;
  }

  let typing = tx.text_focused();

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
        if s.complete(chosen) {
          tx.focus("composer", false);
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
    (Key::Escape, false) => escape(s, unix_ms()),
    (Key::Text(text), false)
      if !typing
        && s.thread().is_some()
        && s.preferences.inspector == Visibility::Shown
        && s.diff.tab == Visibility::Hidden =>
    {
      inspector::shortcut(s, text, tx)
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
    .children(banner::banner(s, theme))
    .child(body(s, theme, now, height, narrow))
}

fn overlays(s: &State, theme: &Theme, cx: &Cx<State>, shell: El) -> El {
  let [top, right, bottom, left] = cx.safe_area();

  el()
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
      cx.unix_ms(),
    ))
    .children(usage::usage(
      s,
      theme,
      cx.window_width(),
      cx.window_height(),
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
    .children(component::dialog::dialog(s, theme, cx.window_width()))
    .on_window_focus(|s: &mut State, focused, _| s.focus(focused))
    .on_paste(|s: &mut State, text: &str, _: &mut Tx| s.paste(text))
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

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
  let theme = Theme::from_cx(cx, s.preferences.appearance);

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

  let inspected = s
    .thread()
    .filter(|_| s.preferences.inspector == Visibility::Shown);

  let window = cx.window_width();

  let narrow = window < sidebar::NARROW;

  let width = s.fit_sidebar(window);

  let panel = if narrow {
    (window - inspector::PEEK).max(0.0)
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

  let sidebar = if narrow || s.preferences.sidebar == Visibility::Hidden {
    0.0
  } else {
    width + 1.0
  };

  let aside = if narrow {
    0.0
  } else {
    inspected.map_or(0.0, |_| panel + 1.0)
  };

  let details = s
    .thread()
    .filter(|_| {
      !narrow
        && s.preferences.details == Visibility::Shown
        && window - sidebar - aside >= DETAILED
    })
    .and_then(|thread| s.model.threads().get(&thread));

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
    .children(details.into_iter().flat_map(|thread| {
      [
        el().w(1.0).h_full().fill(theme.palette.line),
        details::details(s, &theme, thread),
      ]
    }));

  let shell = match inspected {
    Some(thread) if !narrow => shell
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
      .child(inspector::inspector(s, &theme, thread, 0.0, panel, now)),
    _ => shell,
  };

  let shell = if narrow {
    el()
      .w_full()
      .h_full()
      .child(shell)
      .children(inspected.into_iter().flat_map(|thread| {
        [
          el()
            .key("inspector-scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(theme.palette.scrim)
            .on_press(|s: &mut State| {
              s.preferences.inspector = Visibility::Hidden;
            }),
          inspector::inspector(s, &theme, thread, 0.0, panel, now)
            .pin(None, Some(0.0), Some(0.0), Some(0.0))
            .elevate(&shadow::pop(theme.dark))
            .transition(
              Transition::move_edge(Edge::Trailing)
                .springs(motion::pair::GLIDE)
                .fade_last(0.01),
            ),
        ]
      }))
      .children(
        (s.frame.sheet() == Visibility::Shown)
          .then(|| sidebar::sheet(s, &theme, now, window))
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
    super::{test_app::TestApp, *},
    mikage_protocol::SessionState,
    rune::{Env, Mods, PopupEntry, Runtime},
    std::assert_matches,
  };

  #[test]
  fn hero_project_menu() {
    let mut state = State::new();

    scene::hero(&mut state);

    let scratch = ProjectId::generate();

    state
      .model
      .apply(&Event::ScratchCreated {
        id: scratch,
        root: "/foo".into(),
      })
      .unwrap();

    let mut runtime = runtime(state);

    press(&mut runtime, "hero-project");

    assert_eq!(
      runtime
        .popup_menu()
        .unwrap()
        .entries()
        .iter()
        .map(|entry| match entry {
          PopupEntry::Item(item) if item.checked => {
            format!("✓ {}", item.title())
          }
          PopupEntry::Item(item) => item.title().to_owned(),
          _ => "-".into(),
        })
        .collect::<Vec<String>>(),
      ["✓ mikage", "site", "-", "No project", "-", "Add project…"],
    );

    runtime.resolve_popup(Some("scratch")).unwrap();

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.selection, Selection::Project(scratch));

    assert!(runtime.elements().into_iter().any(
      |element| element.text.as_deref() == Some("What should we work on?")
    ));
  }

  #[test]
  fn project_scope() {
    let mut state = State::new();

    scene::sidebar(&mut state);

    let requests = state::tests::recorded(&mut state);

    let site = state
      .model
      .projects()
      .iter()
      .find(|(_, project)| project.name == "site")
      .map(|(id, _)| *id)
      .unwrap();

    let mut runtime = runtime(state);

    press(&mut runtime, "project-scope");

    assert_eq!(
      runtime
        .popup_menu()
        .unwrap()
        .entries()
        .iter()
        .map(|entry| match entry {
          PopupEntry::Item(item) if item.checked => {
            format!("✓ {}", item.title())
          }
          PopupEntry::Item(item) => item.title().to_owned(),
          _ => "-".into(),
        })
        .collect::<Vec<String>>(),
      [
        "✓ All projects",
        "-",
        "mikage",
        "No project",
        "site",
        "-",
        "Add project…",
      ],
    );

    runtime.resolve_popup(Some(&site.to_string())).unwrap();

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.scoped(), Some(site));

    let (x, y) = runtime.find(&format!("project-{site}")).unwrap();

    runtime.secondary_down(x, y);

    runtime.secondary_up(x, y);

    runtime.frame(1.0 / 60.0);

    runtime.resolve_popup(Some("remove")).unwrap();

    runtime.frame(1.0 / 60.0);

    press(&mut runtime, "remove-confirm");

    assert_eq!(
      *requests.lock().unwrap(),
      [Request::Command(Command::RemoveProject {
        force: true,
        project: site,
      })]
    );

    let model = &runtime.state.model;

    let threads = model
      .sessions()
      .iter()
      .filter(|(_, session)| {
        session.state == SessionState::Running
          && model.threads()[&session.thread].project == site
      })
      .map(|(id, _)| Event::SessionEnded { id: *id })
      .chain(
        model
          .threads()
          .iter()
          .filter(|(_, thread)| thread.project == site)
          .map(|(id, _)| Event::ThreadDeleted { id: *id }),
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

    runtime.state.settings_project = Some(site);

    for event in threads {
      runtime.state.receive(
        Message::Notification(Notification::Event(Record {
          at: None,
          event,
          sequence: 1,
        })),
        0,
      );
    }

    assert_eq!(
      (
        runtime.state.preferences.project_scope,
        runtime.state.settings_project,
        runtime.state.error.clone(),
      ),
      (None, None, None),
    );
  }

  fn key(state: &mut State, key: Key, cmd: bool, shift: bool) -> bool {
    super::key(
      state,
      &KeyEvent {
        key,
        mods: Mods {
          cmd,
          shift,
          ..Mods::default()
        },
      },
      &mut Tx::default(),
    )
  }

  fn press(runtime: &mut Runtime<State>, key: &str) {
    let (x, y) = runtime.find(key).unwrap();

    runtime.pointer_down(x, y);

    runtime.pointer_up(x, y);

    runtime.frame(1.0 / 60.0);
  }

  fn runtime(state: State) -> Runtime<State> {
    let mut runtime = Runtime::new(
      state,
      view,
      (1100.0, 720.0),
      Env {
        scale: 2.0,
        system_dark: true,
      },
    );

    runtime.frame(0.0);

    runtime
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
    fn case(open: fn(&mut State), closed: fn(&State) -> bool) {
      let mut state = State::new();

      scene::approval(&mut state);

      state.modal = Some(Modal::Settings(Pane::General));

      open(&mut state);

      let sidebar = state.preferences.sidebar;

      let selection = state.selection;

      for (pressed, cmd) in [
        (Key::Backspace, true),
        (Key::Enter, false),
        (Key::Enter, true),
      ] {
        key(&mut state, pressed, cmd, false);

        assert_eq!(state.error, None);
      }

      if state.modal.is_some() {
        for pressed in ['0', 'b', 'n'] {
          key(&mut state, Key::Command(pressed), true, false);
        }

        assert_eq!(
          (state.preferences.sidebar, state.selection),
          (sidebar, selection)
        );
      }

      assert!(!closed(&state));

      assert!(key(&mut state, Key::Escape, false, false));

      assert!(closed(&state));

      assert_eq!(state.error, None);
    }

    case(
      |state| state.dialog = Some(Dialog::Rewind(RunId::generate())),
      |state| state.dialog.is_none() && state.modal.is_some(),
    );
    case(
      |state| state.modal = Some(Modal::Usage(UsageView::default())),
      |state| state.modal.is_none(),
    );
    case(|_| {}, |state| state.modal.is_none());
    case(
      |state| {
        state.popover = Some(Popover::Permissions);
        state.modal = None;
      },
      |state| state.popover.is_none(),
    );
    case(
      |state| {
        state.frame = Frame::Narrow {
          sheet: Visibility::Shown,
        };
        state.modal = None;
      },
      |state| state.frame.sheet() == Visibility::Hidden,
    );
    case(
      |state| {
        state.diff.maximized = true;
        state.modal = None;
        state.preferences.inspector = Visibility::Shown;
      },
      |state| !state.diff.maximized,
    );
    case(
      |state| {
        state.modal = None;
        state.frame = state.frame.fit(0.0);
        state.preferences.inspector = Visibility::Shown;
      },
      |state| state.preferences.inspector == Visibility::Hidden,
    );
  }

  #[test]
  fn focus() {
    #[track_caller]
    fn case(open: fn(&mut State)) {
      let mut state = State::new();

      scene::demo(&mut state);

      let mut runtime = runtime(state);

      runtime.hooks.on_key_capture = Some(super::key);

      press(&mut runtime, "composer");

      runtime.update(|s, _| open(s));

      runtime.frame(1.0);

      let mut typed = |key: Key| {
        runtime.key(KeyEvent {
          key,
          mods: Mods::default(),
        });

        runtime.frame(1.0);

        runtime.state.composed().text.text.clone()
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
        .map(|thread| Dialog::Confirm(Confirm::DeleteThread(thread)));
    });
  }

  #[test]
  fn inside() {
    #[track_caller]
    fn case(key: &str, open: fn(&mut State), opened: fn(&State) -> bool) {
      let mut state = State::new();

      scene::demo(&mut state);

      open(&mut state);

      let mut runtime = runtime(state);

      press(&mut runtime, key);

      assert!(opened(&runtime.state));
    }

    case(
      "settings-header",
      |s| s.modal = Some(Modal::Settings(Pane::General)),
      |s| s.modal == Some(Modal::Settings(Pane::General)),
    );
    case(
      "usage-dialog",
      |s| s.modal = Some(Modal::Usage(UsageView::default())),
      |s| s.modal == Some(Modal::Usage(UsageView::default())),
    );
    case(
      "delete-dialog",
      |s| {
        s.dialog = s
          .thread()
          .map(|thread| Dialog::Confirm(Confirm::DeleteThread(thread)));
      },
      |s| s.dialog.is_some(),
    );
    case(
      "palette-footer",
      |s| s.open_palette(None, &mut Tx::default()),
      |s| s.palette.is_some(),
    );
  }

  #[test]
  fn permissions() {
    let mut state = State::new();

    scene::queued(&mut state);

    let thread = state.thread().unwrap();

    let requests = state::tests::recorded(&mut state);

    let mut runtime = runtime(state);

    press(&mut runtime, "permissions");

    assert_ne!(runtime.find("permission-auto"), None);

    press(&mut runtime, "permission-auto");

    press(&mut runtime, "permission-full-access");

    assert_eq!(
      *requests.lock().unwrap(),
      [Request::Command(Command::Configure {
        option: "mode".into(),
        thread,
        value: "bypassPermissions".into(),
      })],
    );

    assert!(key(&mut runtime.state, Key::Escape, false, false));

    assert!(runtime.state.popover.is_none());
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
    let mut state = State::new();

    scene::picker(&mut state);

    state.popover = None;

    let requests = state::tests::recorded(&mut state);

    let mut runtime = runtime(state);

    press(&mut runtime, "model-picker");

    press(&mut runtime, "picker-manage");

    assert_eq!(runtime.state.modal, Some(Modal::Settings(Pane::Providers)));

    runtime.state.modal = None;

    runtime.state.popover = Some(Popover::Picker(Picker::default()));

    runtime.invalidate();

    runtime.frame(1.0 / 60.0);

    press(&mut runtime, "picker-add-provider");

    assert_matches!(runtime.state.dialog, Some(Dialog::AddProvider(_)));

    runtime.state.dialog = None;

    runtime.state.modal = None;

    runtime.state.popover = Some(Popover::Picker(Picker::default()));

    runtime.invalidate();

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.find("picker-default"), None);

    assert_ne!(runtime.find("picker-mode"), None);

    assert_eq!(runtime.find("model-claude-code-sonnet-5"), None);

    press(&mut runtime, Picker::MORE);

    assert_ne!(runtime.find("model-claude-code-sonnet-5"), None);

    press(&mut runtime, "speed-fast");

    assert_eq!(
      runtime.state.choices.config(&runtime.state.active()),
      BTreeMap::from([("speed".into(), "fast".into())]),
    );

    press(&mut runtime, "star-claude-code-sonnet");

    let favorite = mikage_protocol::Change {
      key: SettingKey::Favorites {
        harness: "claude-code".parse().unwrap(),
      },
      scope: mikage_protocol::Scope::Global,
      value: Some(vec!["sonnet".to_owned()].into()),
    };

    assert_eq!(
      std::mem::take(&mut *requests.lock().unwrap()),
      [Request::Command(Command::ConfigureSettings {
        changes: vec![favorite.clone()],
      })],
    );

    runtime.state.model.apply(&favorite.into()).unwrap();

    runtime.invalidate();

    press(&mut runtime, "rail-favorites");

    assert_eq!(
      runtime
        .state
        .models(runtime.state.picker().unwrap())
        .shown
        .iter()
        .map(|(_, _, value)| value.value.as_str())
        .collect::<Vec<&str>>(),
      ["sonnet"],
    );

    press(&mut runtime, "rail-codex");

    press(&mut runtime, "model-codex-gpt-6.2-sol");

    assert_eq!(runtime.state.active(), "codex".parse().unwrap());

    assert_eq!(
      runtime.state.choices.config(&runtime.state.active()),
      BTreeMap::from([("model".into(), "gpt-6.2-sol".into())]),
    );

    press(&mut runtime, "picker-default");

    let changes = [
      (SettingKey::Harness, "codex"),
      (
        SettingKey::Option {
          harness: "codex".parse().unwrap(),
          option: "model".into(),
        },
        "gpt-6.2-sol",
      ),
    ]
    .map(|(key, value)| mikage_protocol::Change {
      key,
      scope: mikage_protocol::Scope::Global,
      value: Some(value.into()),
    })
    .to_vec();

    assert_eq!(
      *requests.lock().unwrap(),
      [Request::Command(Command::ConfigureSettings {
        changes: changes.clone(),
      })],
    );

    assert_eq!(runtime.state.choices, Choices::default());

    for change in changes {
      runtime.state.model.apply(&change.into()).unwrap();
    }

    runtime.invalidate();

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.active(), "codex".parse().unwrap());

    assert_eq!(runtime.find("picker-default"), None);

    runtime.state.picker_mut().unwrap().search = TextEdit::new("sonnet");

    assert!(key(&mut runtime.state, Key::Enter, false, false));

    assert_eq!(runtime.state.active(), "claude-code".parse().unwrap());

    assert_eq!(
      runtime.state.choices.config(&runtime.state.active()),
      BTreeMap::from([("model".into(), "sonnet".into())]),
    );

    assert!(key(&mut runtime.state, Key::Escape, false, false));

    assert!(runtime.state.popover.is_none());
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

    let mut state = State::new();

    scene::inspector(&mut state);

    let project = state.project().unwrap();

    state.branches.insert(
      project,
      Listing::Ready(Branches {
        current: Some("foo".into()),
        names: vec!["foo".into()],
      }),
    );

    let mut runtime = runtime(state);

    let pick = |runtime: &mut Runtime<State>, key: &str, id: &str| {
      press(runtime, key);

      let checked = checked(runtime.popup_menu().unwrap().entries());

      runtime.resolve_popup(Some(id)).unwrap();
      runtime.frame(1.0 / 60.0);

      checked
    };

    assert_eq!(
      runtime
        .elements()
        .into_iter()
        .filter(|element| element.path.contains("inspector-stat"))
        .filter_map(|element| element.text)
        .collect::<Vec<String>>(),
      ["+7", "-1"],
    );

    assert_eq!(
      pick(&mut runtime, "inspector-scope", "uncommitted"),
      ["changes"],
    );

    assert_eq!(runtime.find("inspector-base"), None);

    assert_eq!(
      pick(&mut runtime, "inspector-scope", "changes"),
      ["uncommitted"],
    );

    assert_eq!(
      pick(&mut runtime, "inspector-base", "ref-foo"),
      ["automatic"],
    );

    press(&mut runtime, "inspector-whitespace");

    assert_eq!(
      runtime.state.diff.options,
      DiffOptions {
        base: Some("foo".into()),
        ignore_whitespace: false,
        scope: DiffScope::Changes,
      },
    );

    assert_eq!(
      pick(&mut runtime, "inspector-base", "automatic"),
      ["ref-foo"]
    );

    assert_eq!(runtime.state.diff.options.base, None);

    let thread = runtime.state.thread().unwrap();

    let turns = runtime.state.turns(thread);

    let label = |runtime: &Runtime<State>| {
      runtime
        .elements()
        .into_iter()
        .filter(|element| element.path.contains("inspector-scope"))
        .filter_map(|element| element.text)
        .collect::<Vec<String>>()
    };

    assert_eq!(pick(&mut runtime, "inspector-scope", "latest"), ["changes"]);

    assert_eq!(label(&runtime), ["Latest turn"]);

    assert_eq!(runtime.find("inspector-base"), None);

    assert_eq!(
      runtime.state.diff.options.scope,
      DiffScope::Turn {
        run: *turns.last().unwrap(),
      },
    );

    assert_eq!(
      pick(
        &mut runtime,
        "inspector-scope",
        &format!("turn-{}", turns[0])
      ),
      ["latest"],
    );

    assert_eq!(label(&runtime), ["Turn 1"]);

    assert_eq!(
      runtime.state.diff.options.scope,
      DiffScope::Turn { run: turns[0] },
    );

    press(&mut runtime, "inspector-scope");

    let Some(PopupEntry::Submenu {
      enabled: true,
      menu,
      ..
    }) = runtime.popup_menu().unwrap().entries().last().cloned()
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
    let mut state = State::new();

    scene::readme(&mut state);

    let thread = state.thread().unwrap();

    let (run, index) = state
      .expanded
      .iter()
      .find_map(|key| {
        let (run, index) = key.strip_prefix("run-")?.split_once("/change-")?;
        Some((run.parse::<RunId>().ok()?, index.parse::<usize>().ok()?))
      })
      .unwrap();

    state.preferences.inspector = Visibility::Hidden;

    let mut runtime = Runtime::new(
      state,
      view,
      (1100.0, 1400.0),
      Env {
        scale: 2.0,
        system_dark: true,
      },
    );

    runtime.frame(0.0);

    press(&mut runtime, &format!("run-{run}/change-{index}/open"));

    assert_eq!(runtime.state.preferences.inspector, Visibility::Shown);

    assert_eq!(runtime.state.diff_scope(thread), Scope::Tool { index, run },);

    assert_eq!(
      runtime
        .state
        .diff
        .state
        .files()
        .iter()
        .map(rune_kit::diff::FileDiff::path)
        .collect::<Vec<&str>>(),
      ["crates/mikage-ui/src/component/sidebar.rs"],
    );

    assert_eq!(
      runtime
        .elements()
        .into_iter()
        .filter(|element| element.path.contains("inspector-scope"))
        .filter_map(|element| element.text)
        .collect::<Vec<String>>(),
      ["Tool call"],
    );
  }

  #[test]
  fn launcher() {
    let mut state = State::new();

    scene::inspector(&mut state);

    state.mode = Mode::Scene;

    let mut runtime = runtime(state);

    press(&mut runtime, "inspector-tab-close");

    assert!(runtime.find("inspector-launcher").is_some());

    assert_eq!(runtime.find("inspector-toolbar"), None);

    assert!(key(&mut runtime.state, Key::Text("t".into()), false, false));

    let thread = runtime.state.thread().unwrap();

    assert_eq!(runtime.state.drawers[&thread].visibility, Visibility::Shown,);

    assert!(key(&mut runtime.state, Key::Text("d".into()), false, false));

    assert_eq!(runtime.state.diff.tab, Visibility::Shown);
  }

  #[test]
  fn inspector_states() {
    #[track_caller]
    fn case(scene: fn(&mut State), expected: &[&str]) {
      let mut state = State::new();

      scene(&mut state);

      let elements = runtime(state).elements();

      assert_eq!(
        [
          "inspector-empty",
          "inspector-error",
          "inspector-files",
          "inspector-loading",
        ]
        .into_iter()
        .filter_map(|key| {
          let texts = elements
            .iter()
            .filter(|element| element.path.contains(key))
            .filter_map(|element| element.text.clone())
            .collect::<Vec<String>>();

          match (key, texts.as_slice()) {
            (_, []) => None,
            ("inspector-files", _) => Some(key.to_owned()),
            _ => Some(format!("{key}: {}", texts.join(" "))),
          }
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
    let mut state = State::new();

    scene::inspector(&mut state);

    let mut runtime = runtime(state);

    let shown = |runtime: &Runtime<State>| {
      ["transcript", "inspector", "toggle-terminal"]
        .map(|key| runtime.find(key).is_some())
    };

    assert_eq!(shown(&runtime), [true, true, true]);

    press(&mut runtime, "inspector-maximize");

    assert_eq!(shown(&runtime), [false, true, true]);

    press(&mut runtime, "inspector-maximize");

    assert_eq!(shown(&runtime), [true, true, true]);
  }

  #[test]
  fn resize() {
    let mut state = State::new();

    scene::inspector(&mut state);

    let mut runtime = runtime(state);

    let drag = |runtime: &mut Runtime<State>, key: &str, dx: f32| {
      let (x, y) = runtime.find(key).unwrap();

      runtime.pointer_down(x, y);

      runtime.pointer_move(x + dx, y);

      runtime.pointer_up(x + dx, y);

      runtime.frame(1.0 / 60.0);

      (
        runtime.state.preferences.sidebar_width,
        runtime.state.preferences.inspector_width,
        runtime.state.resizing,
      )
    };

    assert_eq!(
      drag(&mut runtime, "sidebar-resize", 40.0),
      (296.0, 540.0, None)
    );

    assert_eq!(
      drag(&mut runtime, "inspector-resize", 40.0),
      (296.0, 403.0, None),
    );

    press(&mut runtime, "sidebar-resize");

    press(&mut runtime, "sidebar-resize");

    assert_eq!(runtime.state.preferences.sidebar_width, 256.0);
  }

  #[test]
  fn inbox() {
    let mut state = State::new();

    scene::demo(&mut state);

    let title = |state: &State, thread: ThreadId| {
      state.model.threads()[&thread].title.clone()
    };

    assert!(key(&mut state, Key::Command('0'), true, false));

    assert_eq!(state.selection, Selection::Inbox);

    assert_eq!(
      title(&state, state.attended().unwrap()),
      "Fix flaky reconnect test",
    );

    assert!(key(&mut state, Key::Text("j".into()), false, false));

    assert_eq!(state.cursor, Some(state.waiting()[0]));

    assert!(key(&mut state, Key::Command('n'), true, false));

    assert_eq!(
      state.selection,
      Selection::Project(state.project().unwrap())
    );

    assert!(key(&mut state, Key::Command('0'), true, false));

    assert!(key(&mut state, Key::Text("o".into()), false, false));

    assert_eq!(
      title(&state, state.thread().unwrap()),
      "Fix flaky reconnect test",
    );

    state
      .model
      .apply(&Event::ThreadSnoozed {
        id: state.thread().unwrap(),
        until: Timestamp::from(unix_ms() + 60_000),
      })
      .unwrap();

    assert!(key(&mut state, Key::Command('0'), true, false));

    assert_eq!(state.attended(), None);

    assert!(!key(&mut state, Key::Enter, false, false));
  }

  #[test]
  fn nav() {
    let mut state = State::new();

    scene::demo(&mut state);

    let mut runtime = runtime(state);

    press(&mut runtime, "automations");

    assert_eq!(runtime.state.selection, Selection::Automations);

    assert_ne!(runtime.find("automation-request"), None);

    press(&mut runtime, "model-picker");

    assert_ne!(runtime.find("model-menu"), None);

    assert!(key(&mut runtime.state, Key::Escape, false, false));

    runtime.invalidate();

    runtime.frame(1.0 / 60.0);

    press(&mut runtime, "inbox");

    assert_eq!(runtime.state.selection, Selection::Inbox);

    press(&mut runtime, "new-thread");

    assert_eq!(
      runtime.state.selection,
      Selection::Project(runtime.state.project().unwrap()),
    );

    let site = runtime
      .state
      .model
      .projects()
      .iter()
      .find(|(_, project)| project.name == "site")
      .map(|(id, _)| *id)
      .unwrap();

    press(&mut runtime, &format!("project-{site}"));

    assert_eq!(
      runtime.state.preferences.collapsed_projects,
      BTreeSet::from([site])
    );

    let (x, y) = runtime.find(&format!("project-{site}")).unwrap();

    runtime.secondary_down(x, y);

    runtime.secondary_up(x, y);

    runtime.frame(1.0 / 60.0);

    assert_eq!(
      runtime
        .popup_menu()
        .unwrap()
        .entries()
        .iter()
        .filter_map(|entry| match entry {
          PopupEntry::Item(item) => Some(item.title().to_owned()),
          _ => None,
        })
        .collect::<Vec<String>>(),
      ["New thread", "Copy path", "Remove project…"],
    );

    runtime.resolve_popup(Some("new-thread")).unwrap();

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.selection, Selection::Project(site));

    press(&mut runtime, &format!("new-thread-{site}"));

    assert_eq!(runtime.state.selection, Selection::Project(site));

    assert_eq!(
      runtime.state.preferences.collapsed_projects,
      BTreeSet::from([site])
    );

    press(&mut runtime, "search");

    assert_eq!(page(&runtime.state), None);
  }

  #[test]
  fn palette() {
    let mut state = State::new();

    scene::demo(&mut state);

    let title = |state: &State| {
      state.model.threads()[&state.thread().unwrap()]
        .title
        .clone()
    };

    assert!(key(&mut state, Key::Command('k'), true, false));

    assert_eq!(page(&state), None);

    search(&mut state, "og images");

    assert!(key(&mut state, Key::Down, false, false));

    assert!(key(&mut state, Key::Enter, false, false));

    assert!(state.palette.is_none());

    assert_eq!(title(&state), "Fix og images");

    assert!(key(&mut state, Key::Command('1'), true, false));

    assert_eq!(title(&state), "Tidy error types");

    assert!(key(&mut state, Key::Command('k'), true, false));

    search(&mut state, "zzz");

    assert_eq!(state.entries(), [Entry::Create]);

    state.drafts.insert(
      DraftKey::Hero,
      Draft {
        attachments: Vec::new(),
        text: TextEdit::new("foo"),
      },
    );

    assert!(key(&mut state, Key::Enter, false, false));

    assert_eq!(
      state.selection,
      Selection::Project(state.project().unwrap())
    );

    assert_eq!(state.composed().text.text, "zzz\n\nfoo");

    assert!(key(&mut state, Key::Command('k'), true, false));

    assert!(key(&mut state, Key::Escape, false, false));

    assert!(state.palette.is_none());
  }

  #[test]
  fn commit() {
    let mut state = State::new();

    scene::demo(&mut state);

    state.preferences.sidebar = Visibility::Hidden;

    let mut runtime = runtime(state);

    press(&mut runtime, "details-commit");

    assert_eq!(
      runtime.state.error.as_deref(),
      Some("Not connected to the mikage server."),
    );

    runtime.state.compose_commit(Publish::Commit);

    assert!(key(&mut runtime.state, Key::Escape, false, false));

    assert!(runtime.state.commits.is_empty());

    let mut state = runtime.state;

    state.compose_commit(Publish::Push);

    state.commit_form_mut().unwrap().message = TextEdit::new("foo");

    let message =
      |state: &State| state.commit_form().map(|form| form.message.text.clone());

    state.submit_commit();

    assert_eq!(message(&state), Some("foo".into()));

    let requests = state::tests::recorded(&mut state);

    state.submit_commit();

    state.submit_commit();

    assert_eq!(state.front(), Layer::Page);

    let command = Command::Commit {
      message: Some("foo".into()),
      publish: Publish::Push,
      thread: state.thread().unwrap(),
    };

    assert_eq!(
      *requests.lock().unwrap(),
      [Request::Command(command.clone())],
    );

    let selection = state.selection;

    state.select(Selection::Inbox);

    state.receive(
      Message::Reply {
        command: command.clone(),
        result: Err("bar".into()),
      },
      0,
    );

    assert_eq!(state.error.as_deref(), Some("bar"));

    state.select(selection);

    assert_eq!(message(&state), Some("foo".into()));

    state.submit_commit();

    state.receive(
      Message::Reply {
        command,
        result: Ok(Response::Done),
      },
      0,
    );

    assert_eq!(message(&state), None);
  }

  #[test]
  fn details() {
    #[track_caller]
    fn case(sidebar: Visibility, docked: bool) {
      let mut state = State::new();

      scene::demo(&mut state);

      state.preferences.sidebar = sidebar;

      let mut runtime = runtime(state);

      assert_eq!(runtime.find("details-machine").is_some(), docked);

      press(&mut runtime, "toggle-details");

      assert_eq!(runtime.state.preferences.details, Visibility::Hidden);

      assert_eq!(runtime.find("details"), None);

      assert_ne!(runtime.find("toggle-details"), None);
    }

    case(Visibility::Hidden, true);
    case(Visibility::Shown, false);
  }

  fn page(state: &State) -> Option<Page> {
    state.palette.as_ref().unwrap().page
  }

  fn search(state: &mut State, query: &str) {
    state.palette.as_mut().unwrap().query = TextEdit::new(query);
  }

  #[test]
  fn palette_pages() {
    let mut state = State::new();

    scene::demo(&mut state);

    assert!(super::key(
      &mut state,
      &KeyEvent {
        key: Key::Command('a'),
        mods: Mods {
          alt: true,
          cmd: true,
          shift: true,
          ..Mods::default()
        },
      },
      &mut Tx::default(),
    ));

    assert_eq!(page(&state), Some(Page::Appearance));

    assert_eq!(
      state.entries(),
      [
        Entry::Appearance(Appearance::System),
        Entry::Appearance(Appearance::Light),
        Entry::Appearance(Appearance::Dark),
      ],
    );

    assert!(key(&mut state, Key::Escape, false, false));

    assert_eq!(page(&state), None);

    search(&mut state, "appearance");

    assert!(key(&mut state, Key::Enter, false, false));

    assert!(key(&mut state, Key::Down, false, false));

    assert!(key(&mut state, Key::Enter, false, false));

    assert_eq!(state.preferences.appearance, Appearance::Light);

    assert!(state.palette.is_none());

    assert!(key(&mut state, Key::Command('k'), true, false));

    search(&mut state, "copy other");

    assert_eq!(
      state.entries(),
      [Entry::Action(Action::Page(Page::CopyOther))]
    );

    assert!(key(&mut state, Key::Enter, false, false));

    assert_eq!(page(&state), Some(Page::CopyOther));

    assert_eq!(
      state.entries(),
      [
        Entry::Action(Action::CopyThreadId),
        Entry::Action(Action::CopyBranch),
        Entry::Action(Action::CopyPath),
      ],
    );

    assert!(key(&mut state, Key::Backspace, false, false));

    assert_eq!(page(&state), None);

    search(&mut state, "new thread in...");

    assert!(key(&mut state, Key::Enter, false, false));

    assert_eq!(page(&state), Some(Page::Projects));

    assert_eq!(
      state
        .entries()
        .into_iter()
        .map(|entry| match entry {
          Entry::Project(project) =>
            state.model.projects()[&project].name.clone(),
          entry => format!("{entry:?}"),
        })
        .collect::<Vec<String>>(),
      ["mikage", "Scratch", "site"],
    );

    assert!(key(&mut state, Key::Escape, false, false));

    search(&mut state, "settings");

    assert_eq!(
      state.entries(),
      [
        Entry::Action(Action::OpenSettings),
        Entry::Setting(Pane::General),
        Entry::Setting(Pane::Appearance),
        Entry::Setting(Pane::Keybindings),
        Entry::Setting(Pane::Providers),
        Entry::Setting(Pane::Threads),
        Entry::Setting(Pane::Worktrees),
        Entry::Setting(Pane::Archive),
      ],
    );

    search(&mut state, "color scheme");

    assert_eq!(state.entries(), [Entry::Setting(Pane::Appearance)]);

    assert!(key(&mut state, Key::Enter, false, false));

    assert_eq!(state.modal, Some(Modal::Settings(Pane::Appearance)));

    assert!(key(&mut state, Key::Escape, false, false));

    assert_eq!(state.modal, None);
  }

  #[test]
  fn settings() {
    let mut state = State::new();

    scene::demo(&mut state);

    assert!(key(&mut state, Key::Command(','), true, false));

    assert_eq!(state.modal, Some(Modal::Settings(Pane::General)));

    state.editors = vec![
      Editor {
        app: "Foo",
        name: "Foo",
      },
      Editor {
        app: "Bar",
        name: "Bar",
      },
    ];

    state.modal = None;

    let mut runtime = runtime(state);

    press(&mut runtime, "settings");

    press(&mut runtime, "editor-1");

    assert_eq!(runtime.state.preferences.editor.as_deref(), Some("Bar"));

    press(&mut runtime, "grouping-flat");

    assert_eq!(runtime.state.preferences.grouping, Grouping::Flat);

    press(&mut runtime, "settings-appearance");

    press(&mut runtime, "appearance-dark");

    assert_eq!(runtime.state.preferences.appearance, Appearance::Dark);

    press(&mut runtime, "settings-close");

    assert_eq!(runtime.state.modal, None);
  }

  #[test]
  fn defaults() {
    let mut state = State::new();

    scene::picker(&mut state);

    state.popover = None;

    state.modal = Some(Modal::Settings(Pane::Threads));

    let project = state.projects()[0];

    let requests = state::tests::recorded(&mut state);

    let mut runtime = runtime(state);

    let pick = |runtime: &mut Runtime<State>, key: &str, id: &str| {
      press(runtime, key);

      let titles = runtime
        .popup_menu()
        .unwrap()
        .entries()
        .iter()
        .filter_map(|entry| match entry {
          PopupEntry::Item(item) => Some(item.title().to_owned()),
          _ => None,
        })
        .collect::<Vec<String>>();

      runtime.resolve_popup(Some(id)).unwrap();

      runtime.frame(1.0 / 60.0);

      titles
    };

    let settle = |runtime: &mut Runtime<State>| {
      let Some(Request::Command(Command::ConfigureSettings { changes })) =
        requests.lock().unwrap().pop()
      else {
        panic!("no settings request");
      };

      for change in changes.clone() {
        runtime.state.model.apply(&change.into()).unwrap();
      }

      runtime.invalidate();

      runtime.frame(1.0 / 60.0);

      changes
    };

    let change =
      |scope: mikage_protocol::Scope, key: SettingKey, value: Option<&str>| {
        vec![mikage_protocol::Change {
          value: value.map(|value| key.value(value)),
          key,
          scope,
        }]
      };

    pick(&mut runtime, "default-harness", "codex");

    assert_eq!(
      settle(&mut runtime),
      change(
        mikage_protocol::Scope::Global,
        SettingKey::Harness,
        Some("codex")
      ),
    );

    pick(&mut runtime, "default-option-model", "gpt-6.2-sol");

    assert_eq!(
      settle(&mut runtime),
      change(
        mikage_protocol::Scope::Global,
        SettingKey::Option {
          harness: "codex".parse().unwrap(),
          option: "model".into(),
        },
        Some("gpt-6.2-sol"),
      ),
    );

    pick(&mut runtime, "threads-scope", &project.to_string());

    assert_eq!(runtime.state.settings_project, Some(project));

    pick(&mut runtime, "default-harness", "claude-code");

    assert_eq!(
      settle(&mut runtime),
      change(
        mikage_protocol::Scope::Project(project),
        SettingKey::Harness,
        Some("claude-code"),
      ),
    );

    assert_eq!(
      pick(&mut runtime, "default-harness", "reset")[0],
      "Use All projects",
    );

    assert_eq!(
      settle(&mut runtime),
      change(
        mikage_protocol::Scope::Project(project),
        SettingKey::Harness,
        None
      ),
    );

    assert_eq!(
      runtime.state.model.settings().harness(Some(project)),
      "codex".parse().unwrap(),
    );

    press(&mut runtime, "settings-providers");

    runtime.state.choices.choose("claude-code".parse().unwrap());

    press(&mut runtime, "reprobe-15");

    assert_eq!(runtime.state.active(), "claude-code".parse().unwrap());

    assert_eq!(
      settle(&mut runtime),
      change(
        mikage_protocol::Scope::Global,
        SettingKey::Reprobe,
        Some("15")
      ),
    );
  }

  #[test]
  fn cleanup_days_stay_with_scope() {
    let mut state = State::new();

    scene::worktrees(&mut state);

    let requests = state::tests::recorded(&mut state);

    let projects = state.projects();

    let scopes =
      [projects[0], projects[1]].map(mikage_protocol::Scope::Project);

    for (scope, days) in scopes.into_iter().zip([10, 20]) {
      for (key, value) in [
        (SettingKey::Cleanup, "custom".to_owned().into()),
        (SettingKey::DeleteInactive, SettingValue::Integer(days)),
      ] {
        state
          .model
          .apply(&Event::SettingChanged {
            key,
            scope,
            value: Some(value),
          })
          .unwrap();
      }
    }

    state.settings_project = Some(projects[0]);

    let mut runtime = runtime(state);

    press(&mut runtime, "delete-inactive-days");

    press(&mut runtime, "worktrees-scope");

    runtime
      .resolve_popup(Some(&projects[1].to_string()))
      .unwrap();

    runtime.frame(1.0 / 60.0);

    press(&mut runtime, "settings-general");

    let sent = requests
      .lock()
      .unwrap()
      .iter()
      .filter_map(|request| match request {
        Request::Command(Command::ConfigureSettings { changes }) => {
          Some(changes.clone())
        }
        _ => None,
      })
      .flatten()
      .filter(|change| {
        change.scope == scopes[1]
          && change.value != Some(SettingValue::Integer(20))
      })
      .collect::<Vec<mikage_protocol::Change>>();

    assert_eq!(sent, []);
  }

  #[test]
  fn escape() {
    let mut state = State::new();

    scene::demo(&mut state);

    state.popover = Some(Popover::Picker(Picker::default()));

    assert!(key(&mut state, Key::Escape, false, false));

    assert!(state.popover.is_none());

    assert_eq!(state.error, None);

    state.composed_mut().text = TextEdit::new("foo");

    assert!(!key(&mut state, Key::Escape, false, false));

    state.composed_mut().text = TextEdit::default();

    assert!(key(&mut state, Key::Escape, false, false));

    assert_eq!(
      state.error.as_deref(),
      Some("Not connected to the mikage server."),
    );
  }

  #[test]
  fn shortcuts() {
    let mut state = State::new();

    scene::approval(&mut state);

    let waiting = state.selection;

    assert!(key(&mut state, Key::Command('b'), true, false));

    assert_eq!(state.preferences.sidebar, Visibility::Hidden);

    let project = state.project().unwrap();

    assert!(key(&mut state, Key::Command('n'), true, false));

    assert_eq!(state.selection, Selection::Project(project));

    assert!(key(&mut state, Key::Command('a'), true, true));

    assert_eq!(state.selection, waiting);
  }

  #[test]
  fn branch() {
    #[track_caller]
    fn case(current: Option<&str>, expected: &str) {
      let mut state = State::new();

      scene::hero(&mut state);

      state.branches.insert(
        state.hero().unwrap(),
        Listing::Ready(Branches {
          current: current.map(Into::into),
          names: vec!["foo".into()],
        }),
      );

      let runtime = runtime(state);

      assert_eq!(
        runtime
          .elements()
          .into_iter()
          .find(|element| element.key.as_deref() == Some("branch"))
          .and_then(|element| {
            runtime
              .elements()
              .into_iter()
              .filter(|child| child.path.starts_with(&element.path))
              .find_map(|child| child.text)
          }),
        Some(expected.into()),
      );
    }

    case(Some("foo"), "foo");
    case(None, "HEAD");
  }

  #[test]
  fn branch_stays_with_project() {
    let mut state = State::new();

    scene::hero(&mut state);

    state.select(Selection::None);

    let requests = state::tests::recorded(&mut state);

    let hero = state.hero().unwrap();

    let other = state
      .projects()
      .into_iter()
      .find(|project| *project != hero)
      .unwrap();

    state.branches.insert(
      hero,
      Listing::Ready(Branches {
        current: Some("main".into()),
        names: vec!["foo".into()],
      }),
    );

    let mut runtime = runtime(state);

    press(&mut runtime, "branch");

    runtime.resolve_popup(Some("foo")).unwrap();

    runtime
      .state
      .model
      .apply(&Event::ThreadCreated {
        id: ThreadId::generate(),
        parent: None,
        pending: false,
        project: other,
        title: "bar".into(),
        worktree: "/bar".into(),
      })
      .unwrap();

    runtime.state.composed_mut().text = TextEdit::new("baz");

    runtime.state.submit(false);

    assert_matches!(
      requests.lock().unwrap().last(),
      Some(Request::Create(NewThread { base: None, project, .. }))
        if *project == other
    );
  }

  #[test]
  fn branches_listed_again() {
    let mut state = State::new();

    scene::hero(&mut state);

    let requests = state::tests::recorded(&mut state);

    let project = state.hero().unwrap();

    state.poll(0.0, &mut Tx::default());

    state.receive(
      Message::Reply {
        command: Command::Branches { project },
        result: Err("foo".into()),
      },
      0,
    );

    let mut runtime = runtime(state);

    press(&mut runtime, "branch");

    assert_eq!(
      *requests.lock().unwrap(),
      [
        Request::Command(Command::Branches { project }),
        Request::Command(Command::Branches { project }),
      ],
    );
  }

  #[test]
  fn new_thread() {
    #[track_caller]
    fn case(c: char, alt: bool, shift: bool) {
      let mut state = State::new();

      scene::demo(&mut state);

      let mut runtime = runtime(state);

      runtime.hooks.on_key_capture = Some(super::key);

      for (key, mods) in [
        (
          Key::Command(c),
          Mods {
            alt,
            cmd: true,
            shift,
            ..Mods::default()
          },
        ),
        (Key::Text("foo".into()), Mods::default()),
      ] {
        runtime.key(KeyEvent { key, mods });
        runtime.frame(1.0 / 60.0);
      }

      assert_eq!(runtime.state.thread(), None);

      assert_eq!(runtime.state.composed().text.text, "foo");
    }

    case('n', false, false);
    case('n', false, true);
  }

  #[test]
  fn new_scratch_thread() {
    let mut state = State::new();

    scene::demo(&mut state);

    let requests = state::tests::recorded(&mut state);

    let mut runtime = runtime(state);

    runtime.hooks.on_key_capture = Some(super::key);

    runtime.key(KeyEvent {
      key: Key::Command('n'),
      mods: Mods {
        alt: true,
        cmd: true,
        ..Mods::default()
      },
    });

    runtime.frame(1.0 / 60.0);

    assert_eq!(
      *requests.lock().unwrap(),
      [Request::Scratch { select: true }],
    );

    let project = *runtime.state.model.projects().keys().next().unwrap();

    runtime
      .state
      .sender
      .send(Message::Select(Selection::Project(project)))
      .unwrap();

    runtime.update(|s, tx| {
      s.poll(0.0, tx);
    });

    runtime.frame(1.0 / 60.0);

    runtime.key(KeyEvent {
      key: Key::Text("foo".into()),
      mods: Mods::default(),
    });

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.composed().text.text, "foo");
  }

  #[test]
  fn open_project() {
    let mut state = State::new();

    scene::demo(&mut state);

    let project = *state.model.projects().keys().next().unwrap();

    state
      .sender
      .send(Message::Reply {
        command: Command::OpenProject {
          root: "/foo".into(),
        },
        result: Ok(Response::ProjectOpened { project }),
      })
      .unwrap();

    let mut runtime = runtime(state);

    runtime.update(|s, tx| {
      s.poll(0.0, tx);
    });

    runtime.frame(1.0 / 60.0);

    runtime.key(KeyEvent {
      key: Key::Text("foo".into()),
      mods: Mods::default(),
    });

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.composed().text.text, "foo");
  }

  #[test]
  fn slash() {
    #[track_caller]
    fn case(completion: Key) {
      let mut state = State::new();

      scene::slash(&mut state);

      let mut runtime = runtime(state);

      runtime.hooks.on_key_capture = Some(super::key);

      press(&mut runtime, "composer");

      for key in [completion, Key::Text("foo".into())] {
        runtime.key(KeyEvent {
          key,
          mods: Mods::default(),
        });
        runtime.frame(1.0 / 60.0);
      }

      assert_eq!(runtime.state.composed().text.text, "/review foo");
    }

    case(Key::Enter);
    case(Key::Tab);
  }

  #[test]
  fn slash_files_refused() {
    let mut state = State::new();

    scene::demo(&mut state);

    state.composed_mut().text = TextEdit::new("@");

    let (project, thread) = state.scope().unwrap();

    state.receive(
      Message::Reply {
        command: Command::Files { project, thread },
        result: Err("foo".into()),
      },
      0,
    );

    let runtime = runtime(state);

    assert!(
      runtime
        .elements()
        .into_iter()
        .any(|element| element.text.as_deref() == Some("Could not list files."))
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
      let mut state = State::new();

      scene(&mut state);

      state.preferences.follow_up = FollowUp::Queue;

      let requests = state::tests::recorded(&mut state);

      let target = target(&state);

      let expected = expected(&state);

      let mut runtime = runtime(state);

      runtime.hooks.on_key_capture = Some(super::key);

      press(&mut runtime, &target);

      runtime.frame(1.0 / 60.0);

      if steer {
        runtime.key(KeyEvent {
          key: Key::Enter,
          mods: Mods {
            cmd: true,
            ..Mods::default()
          },
        });

        runtime.frame(1.0 / 60.0);
      }

      assert_eq!(*requests.lock().unwrap(), expected);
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
          interrupt: true,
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
          interrupt: false,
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
  fn send_key() {
    #[track_caller]
    fn case(
      send_key: SendKey,
      follow_up: FollowUp,
      scene: fn(&mut State),
      mods: Mods,
      composer: &str,
      sent: Option<bool>,
    ) {
      let mut state = State::new();

      scene(&mut state);

      state.composed_mut().text = TextEdit::default();

      state.preferences.send_key = send_key;

      state.preferences.follow_up = follow_up;

      let requests = state::tests::recorded(&mut state);

      let expected = sent
        .map(|interrupt| {
          Request::Command(Command::Send {
            attachments: Vec::new(),
            harness: Some(state.active()),
            interrupt,
            text: "foo".parse().unwrap(),
            thread: state.thread().unwrap(),
          })
        })
        .into_iter()
        .collect::<Vec<Request>>();

      let mut runtime = runtime(state);

      runtime.hooks.on_key_capture = Some(super::key);

      press(&mut runtime, "composer");

      for (key, mods) in [
        (Key::Text("foo".into()), Mods::default()),
        (Key::Enter, mods),
      ] {
        runtime.key(KeyEvent { key, mods });
        runtime.frame(1.0 / 60.0);
      }

      assert_eq!(runtime.state.composed().text.text, composer);

      assert_eq!(*requests.lock().unwrap(), expected);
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
      Some(true),
    );

    case(
      SendKey::Enter,
      FollowUp::Queue,
      scene::queued,
      Mods::default(),
      "",
      Some(false),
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
      Some(true),
    );

    case(
      SendKey::CommandEnter,
      FollowUp::Steer,
      scene::queued,
      Mods { shift: true, ..cmd },
      "",
      Some(false),
    );
  }

  #[test]
  fn steer() {
    #[track_caller]
    fn case(paused: bool) {
      let mut state = State::new();

      scene::queued(&mut state);

      let run = RunId::generate();

      let thread = state.thread().unwrap();

      state
        .model
        .apply(&Event::RunQueued {
          attachments: Vec::new(),
          id: run,
          origin: Origin::User,
          prompt: "foo".into(),
          steer: true,
          thread,
        })
        .unwrap();

      if paused {
        state.model.apply(&Event::QueuePaused { thread }).unwrap();
      }

      let runtime = runtime(state);

      assert_eq!(
        runtime.find(&format!("run-{run}/waiting")).is_some(),
        !paused
      );

      assert_eq!(runtime.find(&format!("queued-{run}")).is_some(), paused);
    }

    case(false);
    case(true);
  }

  #[test]
  fn narrow() {
    let mut state = State::new();

    scene::demo(&mut state);

    let thread = state.recent(Shelf::Active)[1].0;

    let mut runtime = Runtime::new(
      state,
      view,
      (393.0, 852.0),
      Env {
        scale: 2.0,
        system_dark: true,
      },
    );

    runtime.frame(0.0);

    assert_eq!(runtime.find("sidebar"), None);

    press(&mut runtime, "show-sidebar");

    assert_eq!(runtime.state.frame.sheet(), Visibility::Shown);

    runtime.pointer_down(388.0, 400.0);

    runtime.pointer_up(388.0, 400.0);

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.state.frame.sheet(), Visibility::Hidden);

    press(&mut runtime, "show-sidebar");

    press(&mut runtime, &format!("thread-{thread}"));

    assert_eq!(
      (runtime.state.frame.sheet(), runtime.state.selection),
      (Visibility::Hidden, Selection::Thread(thread)),
    );

    Action::ToggleSidebar.perform(
      runtime.state.thread(),
      &mut runtime.state,
      &mut Tx::default(),
    );

    assert_eq!(runtime.state.frame.sheet(), Visibility::Shown);

    assert_eq!(runtime.state.preferences.sidebar, Visibility::Shown);
  }

  #[test]
  fn sheet_closes_when_the_window_widens() {
    let at = |state: State, width: f32| {
      let mut runtime = Runtime::new(
        state,
        view,
        (width, 852.0),
        Env {
          scale: 2.0,
          system_dark: true,
        },
      );

      runtime.frame(0.0);

      runtime.frame(1.0 / 60.0);

      runtime.state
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
  fn select_thread() {
    let mut state = State::new();

    scene::demo(&mut state);

    let thread = state.recent(Shelf::Active)[0].0;

    state.selection = Selection::None;

    let mut runtime = runtime(state);

    press(&mut runtime, &format!("thread-{thread}"));

    assert_eq!(runtime.state.selection, Selection::Thread(thread));
  }

  #[test]
  fn terminal() {
    let mut state = State::new();

    scene::terminal(&mut state);

    let mut runtime = runtime(state);

    press(&mut runtime, "terminal-1");

    assert_eq!(runtime.state.terminal, Some(1));

    let chord = |runtime: &mut Runtime<State>, c: char, shift: bool| {
      runtime.key(KeyEvent {
        key: Key::Command(c),
        mods: Mods {
          cmd: true,
          shift,
          ..Mods::default()
        },
      });

      runtime.frame(0.0);

      let drawer = runtime.state.drawer();

      (
        drawer.map_or_else(Vec::new, Drawer::ids),
        drawer.and_then(Drawer::group).map(Group::label),
        runtime.state.terminal,
      )
    };

    assert_eq!(
      chord(&mut runtime, 'd', false),
      (vec![1, 2], Some("Side by side"), Some(2)),
    );

    assert_eq!(
      chord(&mut runtime, 'd', true),
      (vec![1, 2, 3], Some("Stacked"), Some(3)),
    );

    assert_eq!(
      chord(&mut runtime, 'w', false),
      (vec![1, 2], Some("Stacked"), Some(2)),
    );

    assert_eq!(
      chord(&mut runtime, 'n', false),
      (vec![1, 2, 4], Some("Single"), Some(4)),
    );

    assert!(key(&mut runtime.state, Key::Command('j'), true, false));

    assert_eq!(runtime.state.drawer().map(Drawer::ids), None);

    assert!(key(&mut runtime.state, Key::Command('j'), true, false));

    assert_eq!(runtime.state.drawer().map(Drawer::ids), Some(vec![1, 2, 4]));
  }

  #[test]
  fn terminal_close() {
    let mut state = State::new();

    scene::terminal_close(&mut state);

    let mut runtime = runtime(state);

    assert!(runtime.find("close-terminal-dialog").is_some());

    assert!(key(&mut runtime.state, Key::Escape, false, false));

    assert!(runtime.state.dialog.is_none());

    runtime.frame(1.0 / 60.0);

    let thread = runtime.state.thread().unwrap();

    let ask = |s: &mut State| {
      s.dialog =
        Some(Dialog::Confirm(Confirm::CloseTerminal { id: 1, thread }));
    };

    for (button, expected) in [
      ("close-terminal-cancel", Some(vec![1])),
      ("close-terminal-confirm", None),
    ] {
      runtime.update(|s, _| ask(s));

      runtime.frame(1.0 / 60.0);

      press(&mut runtime, button);

      assert!(runtime.state.dialog.is_none());

      assert_eq!(runtime.state.drawer().map(Drawer::ids), expected);
    }

    ask(&mut runtime.state);

    runtime.state.poll(0.0, &mut Tx::default());

    assert!(runtime.state.dialog.is_none());
  }

  #[test]
  fn terminal_jump() {
    let mut state = State::new();

    scene::terminal_scrollback(&mut state);

    let mut runtime = runtime(state);

    press(&mut runtime, "terminal-jump-1");

    let terminal = runtime.state.terminal_mut(1).unwrap();

    assert!(!terminal.unseen);

    runtime.frame(0.0);

    assert!(runtime.find("terminal-jump-1").is_none());
  }

  #[test]
  fn fork() {
    let mut state = State::new();

    let (thread, runs) = state::tests::turned(&mut state, &[&[]]);

    let requests = state::tests::recorded(&mut state);

    let mut runtime = runtime(state);

    press(&mut runtime, &format!("run-{}/fork", runs[0]));

    assert_eq!(
      *requests.lock().unwrap(),
      [Request::Command(Command::ForkThread {
        run: Some(runs[0]),
        thread,
      })],
    );
  }

  #[test]
  fn thread_menu() {
    fn titles(runtime: &Runtime<State>) -> Vec<String> {
      runtime
        .popup_menu()
        .unwrap()
        .entries()
        .iter()
        .map(|entry| match entry {
          PopupEntry::Item(item) => item.title().to_owned(),
          PopupEntry::Submenu { title, .. } => title.clone(),
          _ => "-".into(),
        })
        .collect()
    }

    let mut state = State::new();

    scene::demo(&mut state);

    let (thread, _) = state.recent(Shelf::Active)[0];

    state.select(Selection::Thread(thread));

    assert!(key(&mut state, Key::Command('p'), true, true));

    let mut runtime = runtime(state);

    let (x, y) = runtime.find(&format!("thread-{thread}")).unwrap();

    runtime.secondary_down(x, y);

    runtime.secondary_up(x, y);

    runtime.frame(1.0 / 60.0);

    assert_eq!(
      titles(&runtime),
      [
        "Pin",
        "Snooze",
        "Settle",
        "-",
        "Rename…",
        "-",
        "Copy other",
        "-",
        "Archive",
        "Delete…",
      ],
    );

    runtime.resolve_popup(Some("rename")).unwrap();

    runtime.frame(1.0 / 60.0);

    assert!(runtime.state.renaming(thread, Place::Sidebar).is_some());

    assert!(key(&mut runtime.state, Key::Escape, false, false));

    assert!(runtime.state.renaming.is_none());

    press(&mut runtime, "crumb-title");

    assert_eq!(
      titles(&runtime),
      [
        "Find in thread".into(),
        format!("New thread on mikage/{thread}"),
        "Fork from last response".into(),
        "Pin thread".into(),
        "Snooze thread".into(),
        "Settle thread".into(),
        "-".into(),
        "Rename thread".into(),
        "-".into(),
        "Copy other".into(),
        "-".into(),
        "Archive thread".into(),
        "Delete".into(),
      ],
    );

    runtime.resolve_popup(Some("rename")).unwrap();

    assert!(runtime.state.renaming(thread, Place::Header).is_some());

    assert!(key(&mut runtime.state, Key::Enter, false, false));

    assert!(runtime.state.renaming.is_none());

    press(&mut runtime, "crumb-title");

    runtime.resolve_popup(Some("find")).unwrap();

    assert!(runtime.state.find.is_some());

    press(&mut runtime, "crumb-title");

    runtime.resolve_popup(Some("branch-off")).unwrap();

    let project = runtime.state.model.threads()[&thread].project;

    assert_eq!(
      (
        runtime.state.selection,
        runtime.state.base.get(&project).cloned()
      ),
      (
        Selection::Project(project),
        Some(format!("mikage/{thread}")),
      ),
    );
  }

  #[test]
  fn unsettle() {
    let mut state = State::new();

    scene::settled(&mut state);

    let requests = state::tests::recorded(&mut state);

    let (thread, _) = state.recent(Shelf::Settled)[0];

    state.select(Selection::Thread(thread));

    assert!(key(&mut state, Key::Command('s'), true, true));

    let mut runtime = runtime(state);

    press(&mut runtime, &format!("unsettle-{thread}"));

    let (x, y) = runtime.find(&format!("thread-{thread}")).unwrap();

    runtime.secondary_down(x, y);

    runtime.secondary_up(x, y);

    runtime.frame(1.0 / 60.0);

    assert_eq!(
      runtime
        .popup_menu()
        .unwrap()
        .entries()
        .iter()
        .map(|entry| match entry {
          PopupEntry::Item(item) => item.title().to_owned(),
          PopupEntry::Submenu { title, .. } => title.clone(),
          _ => "-".into(),
        })
        .collect::<Vec<String>>(),
      [
        "Un-settle",
        "-",
        "Rename…",
        "-",
        "Copy other",
        "-",
        "Archive",
        "Delete…",
      ],
    );

    runtime.resolve_popup(Some("unsettle")).unwrap();

    assert_eq!(
      *requests.lock().unwrap(),
      vec![Request::Command(Command::ReopenThread { thread }); 3]
    );
  }

  #[test]
  fn fold() {
    let mut state = State::new();

    scene::demo(&mut state);

    let run = state
      .model
      .runs()
      .iter()
      .find(|(_, run)| run.prompt.starts_with("Port the sidebar"))
      .map(|(id, _)| *id)
      .unwrap();

    let mut runtime = runtime(state);

    let y = |runtime: &Runtime<State>, key: &str| {
      let key = format!("run-{run}/{key}");

      runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_ref() == Some(&key))
        .map(|element| element.target[1])
    };

    let paths = |runtime: &Runtime<State>| {
      let key = format!("run-{run}/message-7");

      runtime
        .elements()
        .into_iter()
        .filter(|element| element.key.as_ref() == Some(&key))
        .map(|element| element.path)
        .collect::<Vec<String>>()
    };

    assert_eq!(y(&runtime, "message-4"), None);

    let reply = paths(&runtime);

    assert_eq!(reply.len(), 1);

    runtime.update(|s, _| s.toggle(&format!("run-{run}/fold")));

    runtime.frame(1.0 / 60.0);

    assert_eq!(paths(&runtime), reply);

    let [before, inside, after, rule, answer] =
      ["steps-0", "message-4", "steps-5", "rule", "message-7"]
        .map(|key| y(&runtime, key).unwrap());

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

    let mut runtime = runtime(state);

    assert!(key(&mut runtime.state, Key::Command('f'), true, false));

    let search = |runtime: &mut Runtime<State>, query: &str| {
      runtime.update(|s, tx| {
        s.find.as_mut().unwrap().query = TextEdit::new(query);
        s.search(tx);
      });

      runtime.frame(1.0 / 60.0);
    };

    let current = |runtime: &Runtime<State>| {
      runtime
        .state
        .find
        .as_ref()
        .unwrap()
        .current
        .clone()
        .unwrap()
        .site
    };

    let status = |runtime: &Runtime<State>| {
      runtime
        .elements()
        .into_iter()
        .find(|element| {
          element.role == "status" && element.path.contains("find")
        })
        .and_then(|element| element.label)
    };

    search(&mut runtime, "foo");

    let spot = |site: String, index: usize| Spot { index, site };

    let r = format!("run-{running}");

    assert_eq!(
      runtime.state.hits(),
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

    assert_eq!(status(&runtime).as_deref(), Some("1 of 4"));

    assert!(runtime.state.expanded.contains(&format!("{r}/thought-0")));

    assert!(runtime.find(Find::CURRENT).is_some());

    assert!(key(&mut runtime.state, Key::Command('g'), true, false));

    assert!(key(&mut runtime.state, Key::Command('g'), true, false));

    runtime.invalidate();

    runtime.frame(1.0 / 60.0);

    assert_eq!(current(&runtime), format!("{r}/tool-1/output"));

    assert_eq!(status(&runtime).as_deref(), Some("3 of 4"));

    assert!(runtime.state.expanded.contains(&format!("{r}/tool-1/all")));

    assert!(runtime.find(Find::CURRENT).is_some());

    assert!(key(&mut runtime.state, Key::Command('g'), true, true));

    assert_eq!(current(&runtime), format!("{r}/tool-1/command"));

    runtime.update(|s, tx| {
      s.seek(true, tx);
      s.seek(true, tx);
      s.seek(true, tx);
    });

    assert_eq!(current(&runtime), format!("{r}/thought-0"));

    runtime.update(|s, tx| s.seek(false, tx));

    assert_eq!(current(&runtime), format!("{r}/message-3"));

    runtime.frame(1.0 / 60.0);

    assert!(runtime.find(Find::CURRENT).is_some());

    let f = format!("run-{folded}");

    search(&mut runtime, "own glyphs");

    assert_eq!(
      runtime.state.hits(),
      [Hit {
        opens: Vec::new(),
        spot: spot(format!("{f}/prompt"), 0),
      }],
    );

    search(&mut runtime, "hand-rolled");

    assert_eq!(
      runtime.state.hits(),
      [Hit {
        opens: vec![
          format!("{f}/fold"),
          format!("{f}/group-0"),
          format!("{f}/thought-0"),
        ],
        spot: spot(format!("{f}/thought-0"), 0),
      }],
    );

    assert!(runtime.state.expanded.contains(&format!("{f}/fold")));

    runtime.frame(1.0);

    let (_, y) = runtime.find(Find::CURRENT).unwrap();

    let [_, top, _, height] = runtime
      .elements()
      .into_iter()
      .find(|element| element.key.as_deref() == Some("transcript"))
      .unwrap()
      .rect;

    assert!(top < y && y < top + height, "{y}");

    search(&mut runtime, "qux");

    assert_eq!(status(&runtime).as_deref(), Some("No matches"));

    assert!(key(&mut runtime.state, Key::Escape, false, false));

    assert!(runtime.state.find.is_none());

    runtime.invalidate();

    runtime.frame(1.0 / 60.0);

    assert_eq!(runtime.find(Find::CURRENT), None);

    assert!(!key(&mut runtime.state, Key::Command('g'), true, false));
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

    let mut runtime = runtime(state);

    let texts = |runtime: &Runtime<State>, index: usize| {
      let path = format!("#!run-{run}%2Ftool-{index}%2Fdetail");

      runtime
        .elements()
        .into_iter()
        .filter(|element| element.path.contains(&path))
        .filter_map(|element| element.text)
        .collect::<Vec<String>>()
    };

    let detail = |runtime: &mut Runtime<State>, index: usize| {
      runtime.click(&format!("run-{run}/tool-{index}"));
      texts(runtime, index)
    };

    assert_eq!(texts(&runtime, 0), Vec::<String>::new());

    runtime.hooks.on_key_capture = Some(super::key);

    let typed = |runtime: &mut Runtime<State>, key: Key| {
      runtime.update(|_, tx| tx.focus(format!("run-{run}/tool-0"), true));
      runtime.frame(1.0 / 60.0);
      let event = KeyEvent {
        key,
        mods: Mods::default(),
      };
      runtime.key(event.clone());
      runtime.key_up(event);
      runtime.frame(1.0 / 60.0);
      runtime
        .state
        .expanded
        .contains(&format!("run-{run}/tool-0"))
    };

    assert!(typed(&mut runtime, Key::Enter));

    assert!(!typed(&mut runtime, Key::Text(" ".into())));

    assert_eq!(
      detail(&mut runtime, 0),
      ["$", "foo", "exit 2", "Exit code 2\nbar"],
    );

    runtime.click(&format!("run-{run}/summary-1"));

    assert_eq!(detail(&mut runtime, 1), ["foo.rs:3-4", "bar"]);

    assert_eq!(detail(&mut runtime, 2), ["foo in bar", "baz"]);

    assert_eq!(detail(&mut runtime, 4), ["https://foo", "bar"]);

    assert_eq!(detail(&mut runtime, 6), [r#"{"foo":1}"#, "bar"]);

    assert_eq!(
      detail(&mut runtime, 8),
      ["$", "bar", &lines(3..=14), "Show all 14 lines"],
    );

    runtime.click(&format!("run-{run}/tool-8/all"));

    runtime.update(|s, _| {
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

    runtime.frame(1.0 / 60.0);

    assert_eq!(
      texts(&runtime, 8),
      ["$", "bar", &lines(1..=15), "Show less"],
    );

    assert_eq!(detail(&mut runtime, 9), Vec::<String>::new());
  }

  #[test]
  fn prompt() {
    let (state, run) = reading();

    let more = format!("run-{run}/more");

    let mut runtime = runtime(state);

    assert!(key(&mut runtime.state, Key::Command('f'), true, false));

    runtime.update(|s, tx| {
      s.find.as_mut().unwrap().query = TextEdit::new("next week");
      s.search(tx);
    });

    assert_eq!(
      runtime.state.hits(),
      [Hit {
        opens: vec![more.clone()],
        spot: Spot {
          index: 0,
          site: format!("run-{run}/prompt"),
        },
      }],
    );

    assert!(runtime.state.expanded.contains(&more));
  }

  fn reading() -> (State, RunId) {
    let mut state = State::new();

    scene::reading(&mut state);

    let thread = state.thread().unwrap();

    let run = state.model.runs_of(thread).next().unwrap().0;

    (state, run)
  }

  #[test]
  fn scroll() {
    fn typed(runtime: &mut Runtime<State>, key: Key) -> (f64, bool) {
      runtime.key(KeyEvent {
        key,
        mods: Mods::default(),
      });
      runtime.frame(1.0);
      runtime.frame(1.0);
      (
        runtime.scroll_offset_f64("transcript").unwrap().1,
        runtime.find("scroll-end").is_some(),
      )
    }

    let (mut state, run) = reading();

    state.expanded.insert(format!("run-{run}/more"));

    let mut runtime = runtime(state);

    runtime.hooks.on_key_capture = Some(super::key);

    press(&mut runtime, "composer");

    let max = runtime.scroll_max_f64("transcript").unwrap().1;

    assert!(max > 0.0);

    assert_eq!(typed(&mut runtime, Key::Home), (0.0, true));

    let (down, _) = typed(&mut runtime, Key::PageDown);

    assert!(0.0 < down && down < max, "{down}");

    assert_eq!(typed(&mut runtime, Key::End), (max, false));

    let (up, shown) = typed(&mut runtime, Key::PageUp);

    assert!(0.0 < up && up < max && shown, "{up}");

    press(&mut runtime, "scroll-end");

    runtime.frame(1.0);

    assert_eq!(runtime.scroll_offset_f64("transcript").unwrap().1, max);

    assert!(key(&mut runtime.state, Key::Command('f'), true, false));

    runtime.frame(1.0 / 60.0);

    runtime.update(|_, tx| tx.focus("find", true));

    assert_eq!(typed(&mut runtime, Key::Home), (max, false));
  }

  #[test]
  fn usage() {
    let mut state = State::new();

    scene::usage(&mut state);

    state.modal = None;

    assert!(key(&mut state, Key::Command('u'), true, false));

    assert_eq!(state.modal, Some(Modal::Usage(UsageView::default())));

    assert!(!key(&mut state, Key::Command('1'), true, true));

    assert!(key(&mut state, Key::Text("t".into()), false, false));

    assert!(key(&mut state, Key::Command('1'), true, true));

    assert!(key(&mut state, Key::Text("l".into()), false, false));

    state.usage_mut().unwrap().filter = Visibility::Shown;

    assert!(key(&mut state, Key::Escape, false, false));

    assert_eq!(
      state.modal,
      Some(Modal::Usage(UsageView {
        metric: Metric::Tokens,
        period: Period::Day,
        ..UsageView::default()
      })),
    );

    assert!(key(&mut state, Key::Escape, false, false));

    assert_eq!(state.modal, None);

    let mut runtime = runtime(state);

    press(&mut runtime, "usage");

    press(&mut runtime, "usage-providers");

    press(&mut runtime, "usage-provider-codex");

    assert_eq!(
      runtime.state.modal,
      Some(Modal::Usage(UsageView {
        filter: Visibility::Shown,
        hidden: ["codex".parse().unwrap()].into(),
        ..UsageView::default()
      })),
    );

    press(&mut runtime, "usage-providers-scrim");

    press(&mut runtime, "usage-close");

    assert_eq!(runtime.state.modal, None);
  }
  #[test]
  fn viewer() {
    let mut state = State::new();

    scene::attachments(&mut state);

    state.thumbnails = Thumbnails::new(Arc::new(|| {}));

    let run = *state
      .model
      .runs()
      .iter()
      .find(|(_, run)| !run.attachments.is_empty())
      .unwrap()
      .0;

    let image = state.model.runs()[&run].attachments[0].clone();

    let mut runtime = runtime(state);

    press(&mut runtime, &format!("run-{run}/attachment-0"));

    assert_eq!(
      runtime.state.modal,
      Some(Modal::Viewer(Viewer {
        images: vec![image.clone()],
        index: 0,
      })),
    );

    press(&mut runtime, "viewer-close");

    assert_eq!(runtime.state.modal, None);

    let images = vec![image, "/foo.png".parse::<Attachment>().unwrap()];

    runtime.state.modal = Some(Modal::Viewer(Viewer {
      images: images.clone(),
      index: 0,
    }));

    let mut case = |pressed: Key, index: usize| {
      assert!(key(&mut runtime.state, pressed, false, false));

      assert_eq!(
        runtime.state.modal,
        Some(Modal::Viewer(Viewer {
          images: images.clone(),
          index,
        })),
      );
    };

    case(Key::Right, 1);
    case(Key::Right, 0);
    case(Key::Left, 1);

    assert!(key(&mut runtime.state, Key::Escape, false, false));

    assert_eq!(runtime.state.modal, None);
  }
}

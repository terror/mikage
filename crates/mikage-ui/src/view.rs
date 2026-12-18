use super::*;

fn body(s: &State, theme: &Theme, now: i64) -> El {
  if let Selection::Thread(thread) = s.selection {
    return col()
      .key("body")
      .w_full()
      .grow(1.0)
      .shrink()
      .min_h(0.0)
      .child(transcript::transcript(s, theme, thread, now))
      .child(
        col()
          .w_full()
          .px(space::SPACE_6)
          .pb(space::SPACE_4)
          .items_center()
          .child(
            el()
              .w_full()
              .max_w(composer::WIDTH)
              .child(composer::composer(s, theme, now)),
          ),
      );
  }

  match s.hero() {
    Some(project) => empty_state::hero(s, theme, project, now),
    None => empty_state::no_projects(theme),
  }
}

fn escape(s: &mut State, tx: &Tx, now: i64) -> bool {
  if s.picker {
    s.picker = false;
    return true;
  }

  if tx.focus_within("path") || !s.composer.text.trim().is_empty() {
    return false;
  }

  let Some(run) = s.thread().and_then(|thread| s.running(thread)) else {
    return false;
  };

  if s.stopping(run, now) {
    return false;
  }

  s.cancel(run, now);

  true
}

pub(crate) fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  let mods = event.mods;

  if mods.alt {
    return false;
  }

  if mods.shift {
    return match &event.key {
      Key::Command('a') => s.attend(),
      _ => false,
    };
  }

  let typing = tx.text_focused();

  match (&event.key, mods.cmd) {
    (Key::Backspace, true) => {
      !typing && s.respond(ApprovalOptionKind::RejectOnce)
    }
    (Key::Enter, true) => !typing && s.respond(ApprovalOptionKind::AllowAlways),
    (Key::Enter, false) => {
      let focused = s
        .approval()
        .is_some_and(|id| tx.focus_within(&format!("approval-{id}")));

      (tx.focused().is_none() || focused)
        && s.respond(ApprovalOptionKind::AllowOnce)
    }
    (Key::Escape, false) => escape(s, tx, unix_ms()),
    (Key::Command(c), _) => match c {
      'b' => {
        s.sidebar = s.sidebar.toggle();
        true
      }
      'n' => s.project().is_some_and(|project| {
        s.select(Selection::Project(project));
        true
      }),
      'o' => {
        State::browse(tx);
        true
      }
      'r' => {
        let failed = s
          .thread()
          .and_then(|thread| s.last_run(thread))
          .filter(|(_, run)| matches!(run.state, RunState::Failed { .. }))
          .map(|(id, _)| id);

        failed.is_some_and(|run| {
          s.retry(run);
          true
        })
      }
      _ => false,
    },
    _ => false,
  }
}

fn main(s: &State, theme: &Theme, now: i64, width: f32, inset: f32) -> El {
  col()
    .key("main")
    .grow(1.0)
    .shrink()
    .min_w(0.0)
    .h_full()
    .min_h(0.0)
    .fill(theme.palette.bg_page)
    .child(header::header(s, theme, width, inset))
    .children(banner::banner(s, theme))
    .child(body(s, theme, now))
}

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
  let theme = Theme::from_cx(cx);

  let now = cx.unix_ms();

  if !s.offline
    && (s
      .model
      .runs()
      .values()
      .any(|run| run.state == RunState::Running)
      || s.model.pending_approvals().next().is_some())
  {
    cx.wake_at_unix(now - now.rem_euclid(1000) + 1000);
  }

  let inset = cx.titlebar_inset();

  let inspected = s.thread().filter(|_| s.inspector == Visibility::Shown);

  let panel = if inspected.is_some() {
    inspector::WIDTH + 1.0
  } else {
    0.0
  };

  let shell = row().w_full().h_full().fill(theme.palette.bg_page);

  let shell = if s.sidebar == Visibility::Hidden {
    shell.child(main(s, &theme, now, cx.window_width() - panel, inset))
  } else {
    shell
      .child(sidebar::sidebar(s, &theme, inset, now))
      .child(el().w(1.0).h_full().fill(theme.palette.line))
      .child(main(
        s,
        &theme,
        now,
        cx.window_width() - sidebar::WIDTH - 1.0 - panel,
        0.0,
      ))
  };

  match inspected {
    Some(thread) => shell
      .child(el().w(1.0).h_full().fill(theme.palette.line))
      .child(inspector::inspector(s, &theme, thread)),
    None => shell,
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    rune::{Env, Mods, Runtime},
  };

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
    fn case(pressed: Key, cmd: bool, shift: bool, handled: bool) {
      let mut state = State::new();

      scene::approval(&mut state);

      assert_eq!(key(&mut state, pressed, cmd, shift), handled);

      assert_eq!(
        state.error.as_deref(),
        handled.then_some("Not connected to the mikage server."),
      );
    }

    case(Key::Backspace, false, false, false);
    case(Key::Backspace, true, false, true);
    case(Key::Enter, false, false, true);
    case(Key::Enter, false, true, false);
    case(Key::Enter, true, false, true);
  }

  #[test]
  fn escape() {
    let mut state = State::new();

    scene::demo(&mut state);

    state.picker = true;

    assert!(key(&mut state, Key::Escape, false, false));

    assert!(!state.picker);

    assert_eq!(state.error, None);

    state.composer = TextEdit::new("foo");

    assert!(!key(&mut state, Key::Escape, false, false));

    state.composer = TextEdit::default();

    assert!(key(&mut state, Key::Escape, false, false));

    assert_eq!(
      state.error.as_deref(),
      Some("Not connected to the mikage server."),
    );
  }

  #[test]
  fn shortcuts() {
    let mut state = State::new();

    scene::approval_held(&mut state);

    let waiting = state.selection;

    assert!(key(&mut state, Key::Command('a'), true, true));

    assert!(state.review);

    assert!(key(&mut state, Key::Command('b'), true, false));

    assert_eq!(state.sidebar, Visibility::Hidden);

    let project = state.project().unwrap();

    assert!(key(&mut state, Key::Command('n'), true, false));

    assert_eq!(state.selection, Selection::Project(project));

    assert!(key(&mut state, Key::Command('a'), true, true));

    assert_eq!(state.selection, waiting);
  }

  #[test]
  fn select_harness() {
    let mut state = State::new();

    scene::hero(&mut state);

    let mut runtime = runtime(state);

    press(&mut runtime, "harness");

    press(&mut runtime, "harness-codex");

    assert_eq!(runtime.state.harness, "codex".parse().unwrap());

    assert!(!runtime.state.picker);
  }

  #[test]
  fn select_thread() {
    let mut state = State::new();

    scene::demo(&mut state);

    let Selection::Thread(thread) = state.selection else {
      panic!("expected thread selection");
    };

    state.selection = Selection::None;

    let unseen = state.unseen.clone();

    state.unseen.insert(thread);

    let mut runtime = runtime(state);

    press(&mut runtime, &format!("thread-{thread}"));

    assert_eq!(runtime.state.selection, Selection::Thread(thread));

    assert_eq!(runtime.state.unseen, unseen);
  }
}

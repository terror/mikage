use super::*;

fn chord(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  let Some(chord) = Chord::of(event) else {
    return false;
  };

  let action = s.keymap.action(chord);

  if !s.reaches(action.map_or(Area::Navigation, |action| action.spec().area)) {
    return false;
  }

  if let Some(action) = action {
    let focused = (action == Action::RenameThread)
      .then(|| sidebar::focused(tx))
      .flatten();

    return action.perform(focused.or(s.thread()), s, tx);
  }

  let mods = event.mods;

  let chord = Chord::held(
    Mods {
      ctrl: false,
      ..mods
    },
    chord.key,
  );

  let Some(reserved) = Reserved::of(chord) else {
    return false;
  };

  match reserved {
    Reserved::Edit | Reserved::Menu => false,
    Reserved::NextMatch | Reserved::PreviousMatch => {
      let seeking = mods.cmd && s.find().is_some();

      if seeking {
        s.seek(reserved == Reserved::NextMatch, tx);
      }

      seeking
    }
    Reserved::PasteInline => {
      !cfg!(target_arch = "wasm32") && paste_inline(s, tx)
    }
    Reserved::Thread => reserved
      .chords()
      .iter()
      .position(|numbered| *numbered == chord)
      .and_then(|index| s.numbered(index))
      .is_some_and(|thread| {
        s.select(Selection::Thread(thread));
        true
      }),
    Reserved::Undo => !tx.text_focused() && s.undo(s.clock.now()),
  }
}

fn composing(s: &State, tx: &Tx) -> Option<Selection> {
  s.side_chat()
    .map(Selection::Thread)
    .into_iter()
    .chain([s.selection])
    .find(|at| tx.focus_within(s.field(*at)))
}

fn dialog(s: &mut State, event: &KeyEvent) -> bool {
  match event.key {
    Key::Enter
      if s
        .overlays
        .dialog
        .as_ref()
        .is_some_and(Dialog::enter_submits) =>
    {
      s.submit_dialog();
      true
    }
    Key::Escape => {
      s.close_top();
      true
    }
    _ => false,
  }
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

    if tx.focus_within(Surface::Diff.key())
      && s.diff.state.selection().is_some()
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
      s.close_top();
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

  if s.sendable(s.selection) {
    return false;
  }

  if s.fresh(s.selection) {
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

  if s.activity.stopping(run, now) {
    return false;
  }

  s.stop(run, now);

  true
}

pub(crate) fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  match s.front() {
    Layer::Dialog => dialog(s, event),
    Layer::Modal => modal(s, event, tx),
    Layer::Palette => palette(s, event, tx),
    front @ (Layer::Inspector
    | Layer::Page
    | Layer::Picker
    | Layer::Popover
    | Layer::Sheet) => shell(s, event, front, tx),
  }
}

fn modal(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  match s.overlays.modal() {
    Some(Modal::Settings(Pane::Keybindings)) if s.rebind.is_some() => {
      s.rebind_key(event)
    }
    Some(Modal::Settings(_)) if event.key == Key::Escape => {
      s.close_top();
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
    s.close_top();
    return true;
  }

  if event.mods.alt || event.mods.shift {
    return false;
  }

  let entries = s.entries();

  let Some(palette) = &mut s.overlays.palette else {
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
        s.close_top();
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

fn paste_inline(s: &State, tx: &mut Tx) -> bool {
  let composing = composing(s, tx);

  if composing.is_none() && (tx.text_focused() || s.drawers.focused().is_some())
  {
    return false;
  }

  tx.read_clipboard(move |s: &mut State, content, tx| {
    if let Some(at) = composing {
      s.draft_in_mut(at).text.paste(content.text());
    } else if s.compose(content.text()) {
      tx.focus("composer", false);
    }
  });

  true
}

fn popover(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
  match s.popover() {
    Some(Popover::Branches(_)) => component::branches::key(s, event, tx),
    Some(Popover::Picker(_)) => component::picker::key(s, event, tx),
    Some(Popover::Git | Popover::Permissions | Popover::Placement) | None => {
      false
    }
  }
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

fn shell(s: &mut State, event: &KeyEvent, front: Layer, tx: &mut Tx) -> bool {
  let mods = event.mods;

  if s.renaming.is_some() && tx.focus_within("rename") {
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
    s.submit(s.selection, true, tx);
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

  if !mods.cmd && popover(s, event, tx) {
    return true;
  }

  if !mods.cmd
    && let Some(at) = composing(s, tx)
    && let Some(completions) = s.completions(at)
  {
    let len = completions.len();

    let text = s.draft_in(at).text.text.clone();

    let chosen = s.slash.at(&text, len);

    if s.slash.key(&event.key, &text, len) {
      return true;
    }

    match &event.key {
      Key::Enter | Key::Tab => {
        if s.complete(at, chosen, tx) {
          return true;
        }
      }
      Key::Escape => {
        s.dismissed = Some((at, text));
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
        .is_some_and(|id| tx.focus_within(&approval::key(id)));

      front == Layer::Page
        && (tx.focused().is_none() || focused)
        && s.respond(ApprovalOptionKind::AllowOnce)
    }
    (Key::End | Key::Home | Key::PageDown | Key::PageUp, false) => {
      scroll(s, &event.key, tx)
    }
    (Key::Escape, false) => escape(s, s.clock.now(), tx),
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

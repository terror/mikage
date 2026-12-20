use super::*;

pub(crate) fn menu(s: &State, id: ThreadId, place: Place) -> PopupMenu {
  let Some(thread) = s.model.threads().get(&id) else {
    return PopupMenu::new();
  };

  let (pin, settle, rename) = match (place, thread.pinned) {
    (Place::Header, false) => ("Pin thread", "Settle thread", "Rename thread"),
    (Place::Header, true) => ("Unpin thread", "Settle thread", "Rename thread"),
    (Place::Sidebar, false) => ("Pin", "Settle", "Rename…"),
    (Place::Sidebar, true) => ("Unpin", "Settle", "Rename…"),
  };

  let shortcut = |key: &str| key.parse::<Shortcut>().unwrap();

  let mut first = Vec::new();

  if place == Place::Header {
    first.push(PopupItem::new("find", "Find in thread"));

    if let Some(branch) = &thread.branch {
      first.push(PopupItem::new(
        "branch-off",
        format!("New thread on {branch}"),
      ));
    }
  }

  if thread.state == ThreadState::Open {
    first
      .push(PopupItem::new("pin", pin).key_equivalent(shortcut("mod+shift+p")));
    first.push(
      PopupItem::new("settle", settle).key_equivalent(shortcut("mod+shift+s")),
    );
  }

  let menu = if first.is_empty() {
    PopupMenu::new()
  } else {
    first
      .into_iter()
      .fold(PopupMenu::new(), PopupMenu::item)
      .separator()
  };

  let copy = PopupMenu::new().item(PopupItem::new("thread-id", "Thread ID"));

  let copy = if thread.branch.is_some() {
    copy.item(PopupItem::new("branch", "Branch"))
  } else {
    copy
  };

  menu
    .item(PopupItem::new("rename", rename))
    .separator()
    .submenu("Copy other", copy.item(PopupItem::new("path", "Path")))
}

pub(crate) fn open(
  s: &State,
  id: ThreadId,
  place: Place,
  anchor: impl Into<PopupAnchor>,
  tx: &mut Tx,
) {
  tx.popup_menu(
    menu(s, id, place),
    anchor,
    move |s: &mut State, picked, tx| {
      if let Some(picked) = picked {
        pick(s, id, place, picked, tx);
      }
    },
  );
}

pub(crate) fn pick(
  s: &mut State,
  id: ThreadId,
  place: Place,
  picked: &str,
  tx: &mut Tx,
) {
  match picked {
    "branch" => {
      if let Some(branch) = s
        .model
        .threads()
        .get(&id)
        .and_then(|thread| thread.branch.clone())
      {
        tx.copy(branch);
      }
    }
    "branch-off" => {
      s.branch_off(id);
      tx.focus_when_shown("composer", false);
    }
    "find" => s.open_find(tx),
    "path" => {
      if let Some(thread) = s.model.threads().get(&id) {
        tx.copy(thread.worktree.to_string());
      }
    }
    "pin" => s.pin(id),
    "rename" => s.rename(id, place, tx),
    "settle" => s.close(id),
    "thread-id" => tx.copy(id.to_string()),
    _ => {}
  }
}

pub(crate) fn title(s: &State, theme: &Theme, style: TextStyle) -> El {
  let p = theme.palette;

  text_input(&s.title, style)
    .key("rename")
    .label("Thread title")
    .color(p.ink)
    .min_w(0.0)
    .px(space::SPACE_1)
    .radius(radius::XS)
    .fill(p.bg_page)
    .border(1.0, p.ink)
    .on_edit(|s: &mut State| &mut s.title)
    .on_focus_change(|s: &mut State, focused, _: &mut Tx| {
      if !focused {
        s.commit_rename();
      }
    })
}

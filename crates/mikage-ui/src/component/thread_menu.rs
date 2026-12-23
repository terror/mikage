use super::*;

pub(crate) fn menu(s: &State, id: ThreadId, place: Place) -> PopupMenu {
  let Some(thread) = s.model.threads().get(&id) else {
    return PopupMenu::new();
  };

  let (pin, rename) = match (place, thread.pinned()) {
    (Place::Header, false) => ("Pin thread", "Rename thread"),
    (Place::Header, true) => ("Unpin thread", "Rename thread"),
    (Place::Sidebar, false) => ("Pin", "Rename…"),
    (Place::Sidebar, true) => ("Unpin", "Rename…"),
  };

  let (snooze, wake, archive, delete) = match (place, thread.archived) {
    (Place::Header, false) => {
      ("Snooze thread", "Wake thread", "Archive thread", "Delete")
    }
    (Place::Header, true) => {
      ("Snooze thread", "Wake thread", "Unarchive thread", "Delete")
    }
    (Place::Sidebar, false) => ("Snooze", "Wake", "Archive", "Delete…"),
    (Place::Sidebar, true) => ("Snooze", "Wake", "Unarchive", "Delete…"),
  };

  let available = |action: Action| action.available(Some(id), s);

  let mut first = Vec::new();

  if place == Place::Header {
    first.push(PopupItem::new("find", "Find in thread"));

    if let Some(branch) = &thread.branch {
      first.push(PopupItem::new(
        "branch-off",
        format!("New thread on {branch}"),
      ));
    }

    first.push(
      PopupItem::new("fork", "Fork from last response")
        .enabled(available(Action::ForkThread)),
    );
  }

  let settle = match (place, thread.is_open()) {
    (Place::Header, false) => ("unsettle", "Un-settle thread"),
    (Place::Header, true) => ("settle", "Settle thread"),
    (Place::Sidebar, false) => ("unsettle", "Un-settle"),
    (Place::Sidebar, true) => ("settle", "Settle"),
  };

  if available(Action::PinThread) {
    first.push(s.keymap.item(Action::PinThread, "pin", pin));
  }

  let menu = first.into_iter().fold(PopupMenu::new(), PopupMenu::item);

  let menu = if available(Action::Page(Page::Snooze)) {
    menu.submenu(snooze, triage::snooze_menu(unix_ms()))
  } else if available(Action::WakeThread) {
    menu.item(PopupItem::new("wake", wake))
  } else {
    menu
  };

  let menu = menu.item(s.keymap.item(Action::SettleThread, settle.0, settle.1));

  let unread = |menu: PopupMenu, at: Place| {
    if place == at && available(Action::MarkUnread) {
      menu.item(s.keymap.item(Action::MarkUnread, "unread", "Mark unread"))
    } else {
      menu
    }
  };

  let menu = unread(menu, Place::Sidebar).separator();

  let copy = PopupMenu::new().item(PopupItem::new("thread-id", "Thread ID"));

  let copy = if available(Action::CopyBranch) {
    copy.item(PopupItem::new("branch", "Branch"))
  } else {
    copy
  };

  unread(menu.item(PopupItem::new("rename", rename)), Place::Header)
    .separator()
    .item(PopupItem::new("link", "Copy link"))
    .submenu("Copy other", copy.item(PopupItem::new("path", "Path")))
    .separator()
    .item(
      PopupItem::new("archive", archive)
        .enabled(available(Action::ArchiveThread)),
    )
    .item(
      PopupItem::new("delete", delete)
        .destructive(true)
        .enabled(available(Action::DeleteThread)),
    )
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
      Action::CopyBranch.perform(Some(id), s, tx);
    }
    "branch-off" => {
      s.branch_off(id);
      tx.focus_when_shown("composer", false);
    }
    "find" => s.open_find(Searched::Thread, tx),
    "fork" => {
      s.fork(id, None);
    }
    "link" => {
      Action::CopyLink.perform(Some(id), s, tx);
    }
    "path" => {
      Action::CopyPath.perform(Some(id), s, tx);
    }
    "archive" => s.archive(id),
    "delete" => {
      s.dialog = Some(Dialog::Confirm(Confirm::DeleteThread(id)));
    }
    "pin" => s.pin(id),
    "rename" => s.rename(id, place, tx),
    "settle" => s.close(id),
    "thread-id" => {
      Action::CopyThreadId.perform(Some(id), s, tx);
    }
    "unread" => s.mark_unread(id),
    "unsettle" => s.reopen(id),
    "wake" => s.snooze(id, None),
    picked => triage::pick(s, id, picked, tx),
  }
}

pub(crate) fn title(theme: &Theme, title: &TextEdit, style: TextStyle) -> El {
  let p = theme.palette;

  text_input(title, style)
    .single_line()
    .key("rename")
    .label("Thread title")
    .color(p.ink)
    .min_w(0.0)
    .px(space::SPACE_1)
    .radius(radius::XS)
    .fill(p.bg_page)
    .border(1.0, p.ink)
    .on_edit_opt(|s: &mut State| {
      s.renaming.as_mut().map(|rename| &mut rename.title)
    })
    .on_focus_change(|s: &mut State, focused, _: &mut Tx| {
      if !focused {
        s.commit_rename();
      }
    })
}

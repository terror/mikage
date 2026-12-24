use super::*;

pub(crate) fn menu(s: &State, id: ThreadId, place: Place) -> PopupMenu {
  let Some(thread) = s.model.threads().get(&id) else {
    return PopupMenu::new();
  };

  let rename = match place {
    Place::Header => "Rename thread",
    Place::Sidebar => "Rename…",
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

  let offer = |menu: PopupMenu, offer: &(Bulk, Vec<ThreadId>)| {
    triage::offer(
      menu,
      Some(&s.keymap),
      offer,
      &offer.0.title(place),
      s.clock.now(),
    )
  };

  let (disposal, triage) = Bulk::offers(s, &[id])
    .into_iter()
    .partition::<Vec<_>, _>(|(bulk, _)| bulk.disposal());

  let menu = first.into_iter().fold(PopupMenu::new(), PopupMenu::item);

  let menu = triage.iter().fold(menu, offer);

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

  let menu = unread(menu.item(PopupItem::new("rename", rename)), Place::Header)
    .separator()
    .item(PopupItem::new("link", "Copy link"))
    .submenu("Copy other", copy.item(PopupItem::new("path", "Path")))
    .separator();

  disposal.iter().fold(menu, offer)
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
    "rename" => s.rename(id, place, tx),
    "thread-id" => {
      Action::CopyThreadId.perform(Some(id), s, tx);
    }
    "unread" => s.mark_unread(id),
    picked => triage::pick(s, &[id], picked, tx),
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

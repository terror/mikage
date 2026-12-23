use super::*;

const ROOMY: f32 = 240.0;

pub(crate) fn bar(s: &State, theme: &Theme, width: f32) -> Option<El> {
  let threads = s.picked();

  if threads.len() < 2 {
    return None;
  }

  let p = theme.palette;

  let count = if width < ROOMY {
    threads.len().to_string()
  } else {
    format!("{} selected", threads.len())
  };

  Some(
    el()
      .key("bulk-bar")
      .w_full()
      .px(space::SPACE_2)
      .pb(space::SPACE_1)
      .child(
        row()
          .w_full()
          .h(36.0)
          .pl(space::SPACE_1_5)
          .pr(space::SPACE_1_5)
          .center_y()
          .radius(radius::MD)
          .fill(p.fill_selected)
          .child(
            icon_button::icon_button(
              theme,
              "bulk-clear",
              &glyph::CROSS,
              24.0,
              "Clear selection (Esc)",
            )
            .on_press(|s: &mut State| {
              s.batch.clear();
            }),
          )
          .child(
            text(count)
              .key("bulk-count")
              .font(typography::CAPTION)
              .color(p.ink)
              .truncate()
              .pl(space::SPACE_1)
              .grow(1.0)
              .shrink()
              .min_w(0.0),
          )
          .children(
            Bulk::offers(s, &threads)
              .into_iter()
              .map(|(bulk, targets)| button(theme, bulk, targets)),
          ),
      ),
  )
}

fn button(theme: &Theme, bulk: Bulk, threads: Vec<ThreadId>) -> El {
  let p = theme.palette;

  let key = format!("bulk-{}", bulk.id());

  let help = match threads.len() {
    0 => bulk.label().to_owned(),
    count => format!("{} {count} threads", bulk.label()),
  };

  let button = icon_button::tinted(
    theme,
    key.clone(),
    (bulk.glyph(), 14.0, p.ink_secondary),
    24.0,
    &help,
  );

  if threads.is_empty() {
    return button.opacity(0.4).disabled(true);
  }

  button.on_press(move |s: &mut State, tx: &mut Tx| {
    if bulk != Bulk::Snooze {
      pick(s, &threads, bulk.id(), tx);
      return;
    }

    let threads = threads.clone();

    tx.popup_menu(
      triage::snooze_menu(unix_ms()),
      &key,
      move |s: &mut State, picked, tx| {
        if let Some(picked) = picked {
          pick(s, &threads, picked, tx);
        }
      },
    );
  })
}

pub(crate) fn menu(s: &State, threads: &[ThreadId]) -> PopupMenu {
  Bulk::offers(s, threads).into_iter().fold(
    PopupMenu::new(),
    |menu, (bulk, targets)| {
      let title = format!("{} ({})", bulk.label(), targets.len());

      match bulk {
        Bulk::Archive => menu
          .separator()
          .item(PopupItem::new(bulk.id(), title).enabled(!targets.is_empty())),
        Bulk::Delete => menu.item(
          PopupItem::new(bulk.id(), format!("{title}\u{2026}"))
            .destructive(true)
            .enabled(!targets.is_empty()),
        ),
        Bulk::Pin
        | Bulk::Settle
        | Bulk::Snooze
        | Bulk::Unpin
        | Bulk::Unsettle
        | Bulk::Wake
          if targets.is_empty() =>
        {
          menu
        }
        Bulk::Snooze => menu.submenu(title, triage::snooze_menu(unix_ms())),
        Bulk::Pin
        | Bulk::Settle
        | Bulk::Unpin
        | Bulk::Unsettle
        | Bulk::Wake => menu.item(PopupItem::new(bulk.id(), title)),
      }
    },
  )
}

pub(crate) fn open(
  s: &State,
  threads: Vec<ThreadId>,
  anchor: impl Into<PopupAnchor>,
  tx: &mut Tx,
) {
  tx.popup_menu(
    menu(s, &threads),
    anchor,
    move |s: &mut State, picked, tx| {
      if let Some(picked) = picked {
        pick(s, &threads, picked, tx);
      }
    },
  );
}

fn pick(s: &mut State, threads: &[ThreadId], picked: &str, tx: &mut Tx) {
  match Bulk::named(picked) {
    Some(Bulk::Delete) => {
      s.dialog = Some(Dialog::Confirm(Confirm::DeleteThreads(
        Bulk::Delete.targets(s, threads),
      )));
    }
    Some(
      bulk @ (Bulk::Archive
      | Bulk::Pin
      | Bulk::Settle
      | Bulk::Unpin
      | Bulk::Unsettle
      | Bulk::Wake),
    ) => s.bulk(bulk, threads, None),
    Some(Bulk::Snooze) | None => {
      if picked == triage::CUSTOM {
        s.snooze_custom(Bulk::Snooze.targets(s, threads), tx);
      } else if let Some(until) = triage::snooze(picked) {
        s.bulk(Bulk::Snooze, threads, Some(until));
      }
    }
  }
}

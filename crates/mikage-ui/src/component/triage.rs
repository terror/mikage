use super::*;

pub(crate) const CUSTOM: &str = "snooze-custom";

pub(crate) fn archive(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let now = s.clock.now();

  let mut projects = Vec::<(ProjectId, Vec<ThreadId>)>::new();

  for (id, thread) in s.model.threads().iter().rev() {
    if !thread.archived {
      continue;
    }

    match projects
      .iter_mut()
      .find(|(project, _)| *project == thread.project)
    {
      Some((_, threads)) => threads.push(*id),
      None => projects.push((thread.project, vec![*id])),
    }
  }

  if projects.is_empty() {
    return col()
      .key("archive-empty")
      .w_full()
      .py(space::SPACE_12)
      .gap(space::SPACE_2)
      .items_center()
      .child(icon(&glyph::ARCHIVE, 24.0).color(p.ink_tertiary))
      .child(
        text("No archived threads")
          .font(typography::ROW_STRONG)
          .color(p.ink),
      )
      .child(
        text("Threads you archive stay here and can be restored at any time.")
          .font(typography::CAPTION)
          .color(p.ink_secondary),
      );
  }

  col()
    .w_full()
    .gap(space::SPACE_3)
    .child(settings::heading(theme, Pane::Archive.setting()))
    .children(projects.into_iter().enumerate().map(
      |(index, (project, threads))| {
        col()
          .key(format!("archive-{project}"))
          .w_full()
          .pt(if index > 0 { space::SPACE_2 } else { 0.0 })
          .gap(space::SPACE_2)
          .child(
            row()
              .px(space::SPACE_4)
              .gap(space::SPACE_2)
              .center_y()
              .child(sidebar::badge(theme, s.model.projects().get(&project)))
              .child(
                text(s.project_name(project))
                  .font(typography::UI_STRONG)
                  .color(p.ink_secondary),
              ),
          )
          .child(settings::group(
            theme,
            threads.into_iter().map(|id| archived(s, theme, id, now)),
          ))
      },
    ))
}

fn archived(s: &State, theme: &Theme, id: ThreadId, now: i64) -> El {
  let p = theme.palette;

  let title = s
    .model
    .threads()
    .get(&id)
    .map_or_else(String::new, |thread| line::flatten(&thread.title));

  let created = id.unix_ms().map_or_else(String::new, |at| {
    format!("Created {}", Elapsed::between(at, now).since())
  });

  row()
    .key(format!("archived-{id}"))
    .w_full()
    .px(space::SPACE_4)
    .py(space::SPACE_3)
    .gap(space::SPACE_2)
    .center_y()
    .child(
      col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .gap(space::SPACE_1)
        .child(
          text(title)
            .font(typography::ROW_STRONG)
            .color(p.ink)
            .truncate(),
        )
        .child(
          text(created)
            .font(typography::CAPTION)
            .color(p.ink_secondary),
        ),
    )
    .child(
      icon_button::icon_button(
        theme,
        format!("unarchive-{id}"),
        &glyph::ARCHIVE_RESTORE,
        28.0,
        "Unarchive",
      )
      .on_press(move |s: &mut State| s.triage(Bulk::Unarchive, &[id])),
    )
    .child(
      icon_button::icon_button(
        theme,
        format!("delete-{id}"),
        &glyph::TRASH,
        28.0,
        "Delete",
      )
      .on_press(move |s: &mut State| s.triage(Bulk::Delete, &[id])),
    )
}

pub(crate) fn custom(
  s: &State,
  theme: &Theme,
  window: f32,
  form: &SnoozeForm,
) -> El {
  let p = theme.palette;

  let until = form.until(s.clock.now(), s.clock.offset);

  let note = match (form.phase.refusal(), until) {
    (Some(refusal), _) => Some(
      text(refusal.to_owned())
        .key("snooze-error")
        .font(typography::CAPTION)
        .color(p.danger)
        .wrap()
        .w_full(),
    ),
    (None, Some(until)) => Some(
      text(SnoozeForm::preview(
        until,
        (s.clock.offset)(i64::from(until)),
      ))
      .key("snooze-preview")
      .font(typography::CAPTION)
      .color(p.ink_secondary),
    ),
    (None, None) => None,
  };

  let date = entry(theme, "snooze-date", "Date", &form.date, "2026-12-31")
    .on_edit_opt(|s: &mut State| match &mut s.overlays.dialog {
      Some(Dialog::Snooze(form)) => Some(&mut form.date),
      _ => None,
    });

  let time = entry(theme, "snooze-time", "Time", &form.time, "9:00 AM")
    .on_edit_opt(|s: &mut State| match &mut s.overlays.dialog {
      Some(Dialog::Snooze(form)) => Some(&mut form.time),
      _ => None,
    });

  let labelled = |label: &'static str, input: El| {
    col()
      .grow(1.0)
      .flex_basis(0.0)
      .min_w(0.0)
      .gap(space::SPACE_1_5)
      .child(text(label).font(typography::UI_STRONG).color(p.ink))
      .child(field::field(theme).w_full().child(input))
  };

  dialog::shell(
    theme,
    "snooze",
    [dialog::CONFIRM, window],
    col()
      .gap(space::SPACE_4)
      .child(dialog::heading(
        theme,
        "Custom snooze",
        match form.threads.len() {
          1 => "Choose when this thread returns to your inbox.",
          _ => "Choose when these threads return to your inbox.",
        },
      ))
      .child(
        row()
          .w_full()
          .gap(space::SPACE_3)
          .child(labelled("Date", date))
          .child(labelled("Time", time)),
      )
      .children(note),
    [
      dialog::cancel(theme, "snooze"),
      Button::new("snooze-confirm", "Snooze")
        .variant(ButtonVariant::Primary)
        .build(theme)
        .on_press(State::submit_dialog),
    ],
  )
}

fn entry(
  theme: &Theme,
  key: &str,
  label: &str,
  edit: &TextEdit,
  placeholder: &str,
) -> El {
  let p = theme.palette;

  text_input(edit, typography::UI)
    .single_line()
    .key(key)
    .label(label.to_owned())
    .placeholder(placeholder.to_owned(), p.ink_tertiary)
    .color(p.ink)
    .grow(1.0)
    .shrink()
    .min_w(0.0)
    .on_input_change_handler(TxHandler::new(|s: &mut State, _| {
      if let Some(Dialog::Snooze(form)) = &mut s.overlays.dialog {
        form.phase.dismiss();
      }
    }))
}

pub(crate) fn offer(
  menu: PopupMenu,
  keymap: Option<&Keymap>,
  (bulk, targets): &(Bulk, Vec<ThreadId>),
  title: &str,
  now: i64,
) -> PopupMenu {
  let item = match keymap {
    Some(keymap) => keymap.item(bulk.action(), bulk.id(), title),
    None => PopupItem::new(bulk.id(), title),
  };

  if bulk.disposal() {
    menu.item(
      item
        .destructive(*bulk == Bulk::Delete)
        .enabled(!targets.is_empty()),
    )
  } else if targets.is_empty() {
    menu
  } else if *bulk == Bulk::Snooze {
    menu.submenu(title, snooze_menu(now))
  } else {
    menu.item(item)
  }
}

pub(crate) fn pick(
  s: &mut State,
  threads: &[ThreadId],
  picked: &str,
  tx: &mut Tx,
) {
  match Bulk::named(picked) {
    Some(
      bulk @ (Bulk::Archive
      | Bulk::Delete
      | Bulk::Pin
      | Bulk::Settle
      | Bulk::Unarchive
      | Bulk::Unpin
      | Bulk::Unsettle
      | Bulk::Wake),
    ) => s.triage(bulk, threads),
    Some(Bulk::Snooze) | None => {
      let threads = Bulk::Snooze.targets(s, threads, None);

      if picked == CUSTOM {
        s.snooze_custom(threads, tx);
      } else if let Some(until) = snooze(picked) {
        s.bulk(Bulk::Snooze, &threads, Some(until));
      }
    }
  }
}

pub(crate) fn snooze(picked: &str) -> Option<Timestamp> {
  picked
    .strip_prefix("snooze:")?
    .parse::<i64>()
    .ok()
    .map(Timestamp::from)
}

pub(crate) fn snooze_menu(now: i64) -> PopupMenu {
  SnoozeChoice::local(now)
    .into_iter()
    .fold(PopupMenu::new(), |menu, choice| {
      let title = if choice.when.is_empty() {
        choice.label
      } else {
        format!("{} \u{b7} {}", choice.label, choice.when)
      };

      menu.item(PopupItem::new(
        format!("snooze:{}", i64::from(choice.until)),
        title,
      ))
    })
    .separator()
    .item(PopupItem::new(CUSTOM, "Custom…"))
}

pub(crate) fn undo(s: &State, theme: &Theme, now: i64) -> Option<El> {
  let undo = s.undoing(now)?;

  let p = theme.palette;

  Some(
    row()
      .key("undo-notice")
      .h(32.0)
      .shrink()
      .min_w(0.0)
      .gap(space::SPACE_0_5)
      .center_y()
      .transition(
        Transition::opacity()
          .combined(Transition::offset(0.0, 6.0))
          .springs(motion::pair::SETTLE),
      )
      .child(
        text(undo.notice())
          .font(typography::CAPTION)
          .color(p.ink_tertiary)
          .truncate()
          .shrink()
          .min_w(0.0),
      )
      .child(
        row()
          .key("undo")
          .h(24.0)
          .px(space::SPACE_1_5)
          .gap(space::SPACE_1)
          .center_y()
          .radius(radius::SM)
          .hover_fill(p.fill_hover)
          .press_fill(p.fill_press)
          .label("Undo")
          .help("Undo  \u{2318}Z")
          .child(icon(&glyph::UNDO, 14.0).color(p.ink_secondary))
          .child(
            text("Undo")
              .font(typography::CAPTION)
              .color(p.ink_secondary),
          )
          .on_press(|s: &mut State| {
            s.undo(s.clock.now());
          }),
      ),
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn snooze() {
    #[track_caller]
    fn case(picked: &str, expected: Option<i64>) {
      assert_eq!(super::snooze(picked), expected.map(Timestamp::from));
    }

    case("snooze:42", Some(42));
    case("snooze:foo", None);
    case("pin", None);
  }
}

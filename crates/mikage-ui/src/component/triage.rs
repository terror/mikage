use super::*;

pub(crate) fn archive(s: &State, theme: &Theme) -> El {
  let p = theme.palette;

  let now = unix_ms();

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
        let found = s.model.projects().get(&project);

        let name = found.map_or_else(String::new, |found| found.name.clone());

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
              .child(sidebar::badge(theme, found))
              .child(
                text(name)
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
      .radius(radius::MD)
      .on_press(move |s: &mut State| s.archive(id)),
    )
    .child(
      icon_button::icon_button(
        theme,
        format!("delete-{id}"),
        &glyph::TRASH,
        28.0,
        "Delete",
      )
      .radius(radius::MD)
      .on_press(move |s: &mut State| {
        s.dialog = Some(Dialog::Confirm(Confirm::DeleteThread(id)));
      }),
    )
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
          .hover_motion(Anim::INSTANT, Anim::INSTANT)
          .label("Undo")
          .child(icon(&glyph::UNDO, 14.0).color(p.ink_secondary))
          .child(
            text("\u{2318}Z to undo")
              .font(typography::CAPTION)
              .color(p.ink_secondary),
          )
          .on_press(|s: &mut State| {
            s.undo(unix_ms());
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

use super::*;

const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

const DIALOG: f32 = 448.0;

const NAV_ITEM: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

const TITLE: TextStyle = TextStyle::new(20.0, 600.0).lh(27.5);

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
      .child(text("No archived threads").font(NAV_ITEM).color(p.ink))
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
    format!("Created {}", Elapsed::between(at, now).ago())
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
        .child(text(title).font(NAV_ITEM).color(p.ink).truncate())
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
      .on_press(move |s: &mut State| s.deleting = Some(id)),
    )
}

pub(crate) fn confirm(s: &State, theme: &Theme, width: f32) -> Option<El> {
  let id = s.deleting?;

  let thread = s.model.threads().get(&id)?;

  let p = theme.palette;

  let card = el()
    .key("delete-dialog")
    .w(DIALOG.min(width - space::SPACE_8))
    .radius(radius::XL)
    .fill(p.surface_float)
    .elevate(&shadow::overlay(theme.dark))
    .child(
      col()
        .w_full()
        .clip_rounded(radius::XL)
        .child(
          col()
            .w_full()
            .px(space::SPACE_6)
            .py(space::SPACE_6)
            .gap(space::SPACE_2)
            .child(
              text(format!(
                "Delete thread \u{201c}{}\u{201d}?",
                line::flatten(&thread.title)
              ))
              .font(TITLE)
              .color(p.ink)
              .wrap_anywhere()
              .w_full(),
            )
            .child(
              text(
                "This permanently clears conversation history for this thread.",
              )
              .font(BODY)
              .color(p.ink_secondary)
              .wrap()
              .w_full(),
            ),
        )
        .child(hairline(p.line))
        .child(
          row()
            .w_full()
            .px(space::SPACE_6)
            .py(space::SPACE_4)
            .gap(space::SPACE_2)
            .justify_end()
            .fill(p.ink.alpha(0.022))
            .child(
              Button::new("delete-cancel", "Cancel")
                .variant(ButtonVariant::Outline)
                .build(theme)
                .on_press(|s: &mut State| s.deleting = None),
            )
            .child(
              Button::new("delete-confirm", "Confirm")
                .variant(ButtonVariant::Danger)
                .build(theme)
                .on_press(|s: &mut State| s.confirm_delete()),
            ),
        ),
    );

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .center()
      .child(
        el()
          .key("delete-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.deleting = None),
      )
      .child(card),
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

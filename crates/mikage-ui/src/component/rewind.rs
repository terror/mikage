use super::*;

const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

const TITLE: TextStyle = TextStyle::new(20.0, 600.0).lh(27.5);

const WIDTH: f32 = 512.0;

pub(crate) fn rewind(s: &State, theme: &Theme, width: f32) -> Option<El> {
  let run = s.rewinding?;

  let files = s.model.runs().get(&run)?.checkpoint.is_some();

  let p = theme.palette;

  let description = if files {
    "Rewind chat to before this message. Your prompt returns to the composer. \
     \u{201c}Revert files too\u{201d} also undoes the edits made since."
  } else {
    "Rewind chat to before this message. Your prompt returns to the composer. \
     This message has no checkpoint, so files stay as they are."
  };

  let card = el()
    .key("rewind-dialog")
    .w(WIDTH.min(width - space::SPACE_8))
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
            .child(text("Edit from here?").font(TITLE).color(p.ink))
            .child(
              text(description)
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
              Button::new("rewind-cancel", "Cancel")
                .variant(ButtonVariant::Outline)
                .build(theme)
                .on_press(|s: &mut State| s.rewinding = None),
            )
            .children(files.then(|| {
              Button::new("rewind-files", "Revert files too")
                .variant(ButtonVariant::Danger)
                .build(theme)
                .on_press(|s: &mut State, tx: &mut Tx| s.rewind(true, tx))
            }))
            .child(
              Button::new("rewind-keep", "Revert and keep changes")
                .variant(ButtonVariant::Primary)
                .build(theme)
                .on_press(|s: &mut State, tx: &mut Tx| s.rewind(false, tx)),
            ),
        ),
    );

  Some(
    el()
      .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
      .center()
      .child(
        el()
          .key("rewind-scrim")
          .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
          .fill(p.scrim)
          .on_press(|s: &mut State| s.rewinding = None),
      )
      .child(card),
  )
}

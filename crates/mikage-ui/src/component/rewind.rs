use super::*;

const WIDTH: f32 = 512.0;

pub(crate) fn rewind(s: &State, theme: &Theme, width: f32) -> Option<El> {
  let run = s.rewinding?;

  let files = s.model.runs().get(&run)?.checkpoint.is_some();

  let description = if files {
    "Rewind chat to before this message. Your prompt returns to the composer. \
     \u{201c}Revert files too\u{201d} also undoes the edits made since."
  } else {
    "Rewind chat to before this message. Your prompt returns to the composer. \
     This message has no checkpoint, so files stay as they are."
  };

  let cancel = |s: &mut State| s.rewinding = None;

  let revert = files.then(|| {
    Button::new("rewind-files", "Revert files too")
      .variant(ButtonVariant::Danger)
      .build(theme)
      .on_press(|s: &mut State, tx: &mut Tx| s.rewind(true, tx))
  });

  let keep = Button::new("rewind-keep", "Revert and keep changes")
    .variant(ButtonVariant::Primary)
    .build(theme)
    .on_press(|s: &mut State, tx: &mut Tx| s.rewind(false, tx));

  Some(dialog::dialog(
    theme,
    "rewind",
    [WIDTH, width],
    cancel,
    dialog::heading(theme, "Edit from here?", description),
    [dialog::cancel(theme, "rewind", cancel)]
      .into_iter()
      .chain(revert)
      .chain([keep]),
  ))
}

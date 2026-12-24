use super::*;

const WIDTH: f32 = 512.0;

pub(crate) fn rewind(
  s: &State,
  theme: &Theme,
  window: f32,
  run: RunId,
) -> Option<El> {
  s.model.runs().get(&run)?;

  let revertible = s.model.revertible(run);

  let reason = match &revertible {
    Ok(_) => None,
    Err(StateError::RunNoCheckpoint { .. }) => {
      Some("This message has no checkpoint".into())
    }
    Err(StateError::WorktreeCheckout { .. }) => {
      Some("This thread works in your own checkout".into())
    }
    Err(StateError::WorktreeShared { .. }) => {
      Some("Another thread is working in this worktree".into())
    }
    Err(StateError::WorktreeSideChat { .. }) => {
      Some("A side chat shares this worktree".into())
    }
    Err(error) => Some(error.to_string()),
  };

  let files = reason.map_or_else(
    || {
      "\u{201c}Revert files too\u{201d} also undoes the edits made since."
        .into()
    },
    |reason: String| format!("{reason}, so files stay as they are."),
  );

  let description = format!(
    "Rewind chat to before this message. Your prompt returns to the composer. \
     {files}"
  );

  let revert = revertible.is_ok().then(|| {
    Button::new("rewind-files", "Revert files too")
      .size(ButtonSize::Md)
      .variant(ButtonVariant::Danger)
      .build(theme)
      .on_press(move |s: &mut State, tx: &mut Tx| s.rewind(run, true, tx))
  });

  let keep = Button::new("rewind-keep", "Revert and keep changes")
    .size(ButtonSize::Md)
    .variant(ButtonVariant::Primary)
    .build(theme)
    .on_press(move |s: &mut State, tx: &mut Tx| s.rewind(run, false, tx));

  Some(dialog::shell(
    theme,
    "rewind",
    [WIDTH, window],
    dialog::heading(theme, "Edit from here?", &description),
    [dialog::cancel(theme, "rewind")]
      .into_iter()
      .chain(revert)
      .chain([keep]),
  ))
}

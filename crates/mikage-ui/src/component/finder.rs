use super::*;

pub(crate) fn finder(s: &State, theme: &Theme) -> Option<El> {
  let find = s.find.as_ref()?;

  let hits = s.hits();

  let at = find
    .current
    .as_ref()
    .and_then(|spot| hits.iter().position(|hit| hit.spot == *spot));

  Some(
    FindBar::new(&find.query)
      .label("Find in thread")
      .placeholder("Find in thread")
      .previous_label("Previous match")
      .next_label("Next match")
      .close_label("Close find")
      .previous_shortcut("shift+enter")
      .next_shortcut("enter")
      .close_shortcut("escape")
      .matches(at, hits.len())
      .on_edit_opt(|s: &mut State| s.find.as_mut().map(|find| &mut find.query))
      .on_change(|s: &mut State, tx: &mut Tx| s.search(tx))
      .on_step(|s: &mut State, forward, tx: &mut Tx| s.seek(forward, tx))
      .on_close(|s: &mut State, _: &mut Tx| s.close_find())
      .build(theme.kit)
      .key("find"),
  )
}

use super::*;

pub(crate) fn palette(s: &mut State) {
  demo(s);
  s.overlays.palette = Some(CommandPalette::default());
}

pub(crate) fn palette_messages(s: &mut State) {
  demo(s);

  s.overlays.palette = Some(CommandPalette {
    query: TextEdit::new("the"),
    ..CommandPalette::default()
  });

  s.search_messages();
}

pub(crate) fn palette_projects(s: &mut State) {
  demo(s);

  s.overlays.palette = Some(CommandPalette {
    page: Some(Page::Projects),
    ..CommandPalette::default()
  });
}

pub(crate) fn palette_themes(s: &mut State) {
  themes(s);

  s.close_top();

  s.choose_theme("paper", None);

  s.overlays.palette = Some(CommandPalette {
    page: Some(Page::Theme),
    ..CommandPalette::default()
  });
}

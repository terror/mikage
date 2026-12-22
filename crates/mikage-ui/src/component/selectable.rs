use super::*;

pub(crate) fn selectable(el: El, palette: &Palette, selected: bool) -> El {
  let (fill, hover) = if selected {
    (palette.fill_selected, palette.fill_selected)
  } else {
    (Color::TRANSPARENT, palette.fill_hover)
  };

  el.fill(fill).hover_fill(hover)
}

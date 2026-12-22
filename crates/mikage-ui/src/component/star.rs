use super::*;

pub(crate) fn star(
  s: &State,
  theme: &Theme,
  key: String,
  harness: &HarnessName,
  model: &str,
  size: f32,
) -> El {
  let p = theme.palette;

  let (glyph, color, label) = if s.favorite(harness, model) {
    (&glyph::STAR_FILLED, p.ink, "Remove from favorites")
  } else {
    (&glyph::STAR, p.ink_tertiary, "Add to favorites")
  };

  let harness = harness.clone();

  let model = model.to_owned();

  el()
    .key(key)
    .size(size, size)
    .center()
    .radius(radius::XS)
    .hover_fill(p.fill_hover)
    .label(label)
    .help(label)
    .child(icon(glyph, 14.0).color(color))
    .on_press(move |s: &mut State| {
      s.toggle_favorite(harness.clone(), model.clone());
    })
}

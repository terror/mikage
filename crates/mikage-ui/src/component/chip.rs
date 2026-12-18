use super::*;

pub(crate) fn chip(
  theme: &Theme,
  leading: Option<&'static Icon>,
  label: String,
  font: TextStyle,
  ink: Color,
) -> El {
  let p = theme.palette;

  row()
    .h(28.0)
    .px(space::SPACE_2_5)
    .gap(space::SPACE_1_5)
    .center_y()
    .radius(radius::FULL)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .children(leading.map(|glyph| icon(glyph, 12.0).color(ink)))
    .child(text(label).font(font).color(ink).truncate_middle())
}

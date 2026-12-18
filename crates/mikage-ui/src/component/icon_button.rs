use super::*;

pub(crate) fn icon_button(
  theme: &Theme,
  key: impl Into<String>,
  glyph: &'static Icon,
  size: f32,
  help: &str,
) -> El {
  let p = theme.palette;

  el()
    .key(key.into())
    .size(size, size)
    .center()
    .radius(radius::SM)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .hover_motion(Anim::INSTANT, Anim::INSTANT)
    .label(help.to_owned())
    .help(help.to_owned())
    .child(icon(glyph, size - 12.0).color(p.ink_tertiary))
}

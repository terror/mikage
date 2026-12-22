use super::*;

pub(crate) fn icon_button(
  theme: &Theme,
  key: impl Into<String>,
  glyph: &'static Icon,
  size: f32,
  help: &str,
) -> El {
  tinted(
    theme,
    key,
    (glyph, size - 12.0, theme.palette.ink_tertiary),
    size,
    help,
  )
}

pub(crate) fn tinted(
  theme: &Theme,
  key: impl Into<String>,
  (glyph, extent, color): (&'static Icon, f32, Color),
  size: f32,
  help: &str,
) -> El {
  let p = theme.palette;

  el()
    .key(key.into())
    .size(size, size)
    .center()
    .radius(radius::MD)
    .hover_fill(p.fill_hover)
    .press_fill(p.fill_press)
    .label(help.to_owned())
    .help(help.to_owned())
    .child(icon(glyph, extent).color(color))
}

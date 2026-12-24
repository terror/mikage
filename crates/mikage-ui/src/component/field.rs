use super::*;

pub(crate) fn field(theme: &Theme) -> El {
  row()
    .px(space::SPACE_2_5)
    .py(space::SPACE_2)
    .center_y()
    .radius(radius::MD)
    .fill(theme.palette.fill_hover)
    .focus_within_ring(0.5, -0.5, theme.palette.focus)
}

pub(crate) fn input(
  theme: &Theme,
  key: &str,
  label: &str,
  edit: &TextEdit,
  placeholder: &str,
) -> El {
  let p = theme.palette;

  text_input(edit, typography::UI)
    .single_line()
    .key(key)
    .label(label.to_owned())
    .placeholder(placeholder.to_owned(), p.ink_tertiary)
    .color(p.ink)
    .flex_w()
}

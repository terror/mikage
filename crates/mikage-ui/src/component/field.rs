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

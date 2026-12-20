use super::*;

pub(crate) fn banner(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let error = s.error.as_ref()?;

  let glyph = if s.offline() {
    el()
      .size(8.0, 8.0)
      .radius(radius::FULL)
      .box_shadow(shadow::ring(p.ink_secondary))
      .looping(LoopSpec::opacity(
        motion::BREATHE_PERIOD,
        0.0,
        motion::BREATHE_LOW,
        1.0,
      ))
  } else {
    icon(&glyph::CROSS, 12.0).color(p.danger)
  };

  Some(
    row()
      .key("banner")
      .w_full()
      .px(space::SPACE_6)
      .justify_center()
      .child(
        row()
          .key("error")
          .w_full()
          .max_w(composer::WIDTH)
          .min_h(40.0)
          .pl(space::SPACE_4)
          .pr(space::SPACE_1_5)
          .py(space::SPACE_1_5)
          .gap(space::SPACE_2_5)
          .center_y()
          .radius(radius::XXL)
          .fill(p.surface_soft)
          .child(glyph)
          .child(
            text(error.clone())
              .font(typography::CAPTION)
              .color(p.ink_secondary)
              .wrap_anywhere()
              .grow(1.0)
              .shrink()
              .min_w(0.0),
          )
          .child(
            Button::new("error-dismiss", "Dismiss")
              .size(ButtonSize::Sm)
              .build(theme)
              .on_press(|s: &mut State| s.error = None),
          ),
      ),
  )
}

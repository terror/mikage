use super::*;

pub(crate) fn banner(s: &State, theme: &Theme) -> Option<El> {
  let pills = notice(s, theme)
    .into_iter()
    .chain(clones::clones(s, theme))
    .collect::<Vec<El>>();

  (!pills.is_empty()).then(|| {
    col()
      .key("banner")
      .w_full()
      .px(space::SPACE_6)
      .gap(space::SPACE_1_5)
      .items_center()
      .children(pills)
  })
}

pub(crate) fn breathing(theme: &Theme) -> El {
  el()
    .size(8.0, 8.0)
    .radius(radius::FULL)
    .box_shadow(shadow::ring(theme.palette.ink_secondary))
    .looping(LoopSpec::opacity(
      motion::BREATHE_PERIOD,
      0.0,
      motion::BREATHE_LOW,
      1.0,
    ))
}

fn notice(s: &State, theme: &Theme) -> Option<El> {
  let p = theme.palette;

  let notice = s.notice()?;

  let glyph = if s.outage().is_some() {
    breathing(theme)
  } else if s.error.is_some() {
    icon(&glyph::CROSS, 12.0).color(p.danger)
  } else {
    icon(&glyph::PAPERCLIP, 14.0).color(p.ink_secondary)
  };

  Some(pill(
    theme,
    "error",
    glyph,
    notice.to_owned(),
    Button::new("error-dismiss", "Dismiss")
      .size(ButtonSize::Sm)
      .build(theme)
      .on_press(State::dismiss),
  ))
}

pub(crate) fn pill(
  theme: &Theme,
  key: impl Into<String>,
  glyph: El,
  notice: String,
  action: El,
) -> El {
  let p = theme.palette;

  row()
    .key(key.into())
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
    .child(el().size(14.0, 14.0).center().child(glyph))
    .child(
      text(notice)
        .font(typography::CAPTION)
        .color(p.ink_secondary)
        .wrap_anywhere()
        .grow(1.0)
        .shrink()
        .min_w(0.0),
    )
    .child(action)
}

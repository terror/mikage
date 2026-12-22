use super::*;

pub(crate) fn keycap(theme: &Theme, keys: &[impl AsRef<str>]) -> El {
  let p = theme.palette;
  keycap_on(keys, p.keycap, p.ink_secondary)
}

pub(crate) fn keycap_on(
  keys: &[impl AsRef<str>],
  fill: Color,
  ink: Color,
) -> El {
  row().gap(space::SPACE_0_5).children(keys.iter().map(|key| {
    el()
      .h(16.0)
      .min_w(16.0)
      .px(space::SPACE_1)
      .center()
      .radius(radius::XS)
      .fill(fill)
      .child(
        text(key.as_ref().to_owned())
          .font(typography::MICRO)
          .color(ink),
      )
  }))
}

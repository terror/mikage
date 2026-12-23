use super::*;

pub(crate) fn play_mark(extent: f32, duration: Option<f64>) -> El {
  let badge = duration.map(|duration| {
    el()
      .pin(None, None, Some(space::SPACE_1), Some(space::SPACE_1))
      .px(space::SPACE_1)
      .radius(radius::SM)
      .fill(Color::BLACK.alpha(0.6))
      .child(
        text(clock::timecode(duration))
          .font(typography::MICRO)
          .color(Color::WHITE),
      )
  });

  el()
    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    .center()
    .a11y_hidden()
    .child(
      el()
        .size(extent, extent)
        .center()
        .radius(radius::FULL)
        .fill(Color::BLACK.alpha(0.6))
        .child(icon(&glyph::PLAY, extent / 2.0).color(Color::WHITE)),
    )
    .children(badge)
}

use super::*;

pub(crate) fn shimmer(
  theme: &Theme,
  key: &str,
  label: &str,
  font: TextStyle,
) -> El {
  let p = theme.palette;

  let label = line::flatten(label);

  if theme.reduced_motion {
    return text(format!("{label}…"))
      .font(font)
      .color(p.ink_secondary)
      .truncate_fade();
  }

  let band = motion::SHIMMER_BAND;

  let width = u16::try_from(label.chars().count())
    .map_or(f32::MAX, |count| f32::from(count) * font.size * 0.6);

  let period = f64::from((width + band) / motion::SHIMMER_SPEED);

  let slide = |from: f32, to: f32| {
    LoopSpec::slide(period, [from, 0.0], [to, 0.0]).easing(Easing::LINEAR)
  };

  let lit = el()
    .key("lit")
    .absolute(0.0, 0.0)
    .w(band)
    .h_full()
    .looping(slide(1.0, -width / band))
    .child(
      text(label.clone())
        .font(font)
        .color(p.ink_strong)
        .nowrap()
        .absolute(0.0, 0.0),
    );

  let sheen = el()
    .key("sheen")
    .absolute(0.0, 0.0)
    .w(band)
    .h_full()
    .clip_fade(band / 2.0, 0.0, band / 2.0, 0.0)
    .looping(slide(-1.0, width / band))
    .child(lit);

  row()
    .key(key.to_owned())
    .clip_x()
    .child(
      text(label)
        .font(font)
        .color(p.ink_secondary)
        .truncate_fade(),
    )
    .child(sheen)
}

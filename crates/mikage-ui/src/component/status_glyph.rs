use super::*;

const SLOT: f32 = 14.0;

fn bar(color: Color) -> Shape {
  Shape::new()
    .view_box(SLOT, SLOT)
    .fill_svg("M3 6.25H11V7.75H3Z", color)
}

pub(crate) fn circle(x: f32, y: f32, r: f32) -> String {
  format!(
    "M{} {y}a{r} {r} 0 1 0 {} 0a{r} {r} 0 1 0 {} 0Z",
    x - r,
    2.0 * r,
    -2.0 * r,
  )
}

fn glyph(theme: &Theme, status: Status, spin: bool) -> El {
  let p = theme.palette;

  let shape = match status {
    Status::Failed => Some(Shape::new().view_box(SLOT, SLOT).stroke_svg(
      "M3.5 3.5L10.5 10.5M10.5 3.5L3.5 10.5",
      1.5,
      LineCap::Round,
      p.danger,
    )),
    Status::Idle => None,
    Status::Limited => Some(Shape::new().view_box(SLOT, SLOT).stroke_svg(
      &format!("{}M7 4.25V7L8.75 8.25", circle(7.0, 7.0, 5.0)),
      1.5,
      LineCap::Round,
      p.signal_connecting,
    )),
    Status::NeedsYou => Some(
      Shape::new()
        .view_box(SLOT, SLOT)
        .stroke_svg(&circle(7.0, 7.0, 5.0), 1.0, LineCap::Round, p.blush)
        .fill_svg(&circle(7.0, 7.0, 3.0), p.blush),
    ),
    Status::Stopped => Some(bar(p.ink_tertiary)),
    Status::Unknown => Some(bar(p.ink_disabled)),
    Status::Unread => Some(
      Shape::new()
        .view_box(SLOT, SLOT)
        .fill_svg(&circle(7.0, 7.0, 3.0), p.ink_secondary),
    ),
    Status::Working => Some(Shape::new().view_box(SLOT, SLOT).stroke_svg(
      "M7 2.25A4.75 4.75 0 1 1 2.25 7",
      1.5,
      LineCap::Round,
      p.ink,
    )),
  };

  let Some(shape) = shape else {
    return el().size(SLOT, SLOT);
  };

  let glyph = canvas(shape)
    .size(SLOT, SLOT)
    .label(status.word())
    .help(status.word());

  if spin && status == Status::Working && !theme.reduced_motion {
    glyph.looping(LoopSpec::rotation(motion::SPIN_PERIOD))
  } else {
    glyph
  }
}

pub(crate) fn status_glyph(theme: &Theme, status: Status) -> El {
  glyph(theme, status, true)
}

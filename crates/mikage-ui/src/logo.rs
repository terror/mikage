use super::*;

const BODY: &str = "M2 18V11a5.25 5.25 0 0 1 10-1.4a5.25 5.25 0 0 1 10 1.4v7a2 2 0 0 1-4 0v-2a2 2 0 0 0-4 0v2a2 2 0 0 1-4 0v-2a2 2 0 0 0-4 0v2a2 2 0 0 1-4 0Z";

pub(crate) fn asleep(size: f32, ink: Color, ground: Color, cheek: Color) -> El {
  ghost(
    size,
    ink,
    cheek,
    Shape::new()
      .view_box(24.0, 24.0)
      .fill_svg(BODY, ink)
      .stroke_svg("M6.5 10.25q1.5 1.25 3 0", 1.0, LineCap::Round, ground)
      .stroke_svg("M14.5 10.25q1.5 1.25 3 0", 1.0, LineCap::Round, ground),
  )
}

fn ellipse(x: f32, y: f32, rx: f32, ry: f32) -> String {
  format!(
    "M{} {y}a{rx} {ry} 0 1 0 {} 0a{rx} {ry} 0 1 0 {} 0Z",
    x - rx,
    2.0 * rx,
    -2.0 * rx,
  )
}

fn ghost(size: f32, ink: Color, cheek: Color, face: Shape) -> El {
  canvas(
    face
      .fill_svg(&ellipse(5.0, 12.5, 1.1, 0.65), cheek)
      .fill_svg(&ellipse(19.0, 12.5, 1.1, 0.65), cheek)
      .fill_svg(&ellipse(12.0, 22.25, 8.0, 1.0), ink.alpha(0.35)),
  )
  .key("logo")
  .size(size, size)
}

pub(crate) fn logo(size: f32, ink: Color, ground: Color, cheek: Color) -> El {
  ghost(
    size,
    ink,
    cheek,
    Shape::new()
      .view_box(24.0, 24.0)
      .fill_svg(BODY, ink)
      .fill_svg(&ellipse(8.0, 10.25, 1.5, 1.5), ground)
      .fill_svg(&ellipse(16.0, 10.25, 1.5, 1.5), ground),
  )
}

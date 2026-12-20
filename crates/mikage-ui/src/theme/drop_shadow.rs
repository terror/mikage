use super::*;

#[derive(Clone, Copy)]
pub(crate) struct DropShadow {
  blur: f32,
  color: Swatch,
  y: f32,
}

impl DropShadow {
  pub(crate) const fn new(y: f32, blur: f32, color: Swatch) -> Self {
    Self { blur, color, y }
  }

  pub(crate) fn resolve(self, dark: bool) -> Shadow {
    Shadow {
      blur: self.blur,
      color: self.color.resolve(dark),
      y: self.y,
      ..Shadow::default()
    }
  }
}

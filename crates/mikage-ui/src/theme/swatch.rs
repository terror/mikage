use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Swatch {
  pub(crate) dark: u32,
  pub(crate) light: u32,
}

impl Swatch {
  pub(crate) const fn new(dark: u32, light: u32) -> Self {
    Self { dark, light }
  }

  pub(crate) fn resolve(self, dark: bool) -> Color {
    Color::srgba(if dark { self.dark } else { self.light })
  }
}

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

  pub(crate) fn over(self, bottom: Self) -> Self {
    Self::new(
      composite(self.dark, bottom.dark),
      composite(self.light, bottom.light),
    )
  }

  pub(crate) fn resolve(self, dark: bool) -> Color {
    Color::srgba(if dark { self.dark } else { self.light })
  }
}

pub(crate) fn composite(top: u32, bottom: u32) -> u32 {
  let [r, g, b, a] = top.to_be_bytes();

  let [br, bg, bb, _] = bottom.to_be_bytes();

  let a = u32::from(a);

  let mix = |top: u8, bottom: u8| {
    u8::try_from(
      (u32::from(top) * a + u32::from(bottom) * (255 - a) + 127) / 255,
    )
    .unwrap()
  };

  u32::from_be_bytes([mix(r, br), mix(g, bg), mix(b, bb), 255])
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn over() {
    assert_eq!(
      Swatch::new(0xffff_ff80, 0x0000_0080)
        .over(Swatch::new(0x0000_00ff, 0xffff_ffff)),
      Swatch::new(0x8080_80ff, 0x7f7f_7fff),
    );
  }
}

use {super::*, drop_shadow::DropShadow};

const FLOAT: [DropShadow; 2] = [
  DropShadow::new(8.0, 16.0, Swatch::new(0x0000_004d, 0x0000_000a)),
  DropShadow::new(4.0, 8.0, Swatch::new(0x0000_004d, 0x0000_0014)),
];

const OVERLAY: [DropShadow; 2] = [
  DropShadow::new(16.0, 32.0, Swatch::new(0x0000_0080, 0x0000_0014)),
  DropShadow::new(8.0, 16.0, Swatch::new(0x0000_004d, 0x0000_0014)),
];

const POP: [DropShadow; 2] = [
  DropShadow::new(12.0, 24.0, Swatch::new(0x0000_0066, 0x0000_000f)),
  DropShadow::new(6.0, 12.0, Swatch::new(0x0000_004d, 0x0000_0014)),
];

#[cfg(test)]
const PRESS: DropShadow =
  DropShadow::new(1.0, 0.0, Swatch::new(0x0000_0033, 0x0000_0014));

fn elevation(drops: [DropShadow; 2], p: &Palette) -> [Shadow; 4] {
  let dark = p.tone.dark();

  let [far, near] = drops.map(|shadow| shadow.resolve(dark));

  let top = if dark { top() } else { Shadow::default() };

  [far, near, ring(p.line_strong), top]
}

pub(crate) fn float(p: &Palette) -> [Shadow; 4] {
  elevation(FLOAT, p)
}

pub(crate) fn overlay(p: &Palette) -> [Shadow; 4] {
  elevation(OVERLAY, p)
}

pub(crate) fn pop(p: &Palette) -> [Shadow; 4] {
  elevation(POP, p)
}

#[cfg(test)]
pub(crate) fn press(dark: bool) -> [Shadow; 1] {
  [Shadow {
    inset: true,
    ..PRESS.resolve(dark)
  }]
}

pub(crate) fn ring(color: Color) -> Shadow {
  Shadow {
    color,
    spread: 0.5,
    ..Shadow::default()
  }
}

fn top() -> Shadow {
  Shadow {
    color: Color::srgba(0xffff_ff0f),
    y: -0.5,
    ..Shadow::default()
  }
}

pub(crate) fn well(color: Color) -> Shadow {
  Shadow {
    inset: true,
    ..ring(color)
  }
}

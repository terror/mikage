use super::*;

pub(crate) fn float(dark: bool) -> [Shadow; 4] {
  if dark {
    [
      drop(8.0, 16.0, 0x0000_004d),
      drop(4.0, 8.0, 0x0000_004d),
      ring(color::LINE_STRONG.resolve(dark)),
      top(),
    ]
  } else {
    [
      drop(8.0, 16.0, 0x0000_000a),
      drop(4.0, 8.0, 0x0000_0014),
      ring(color::LINE_STRONG.resolve(dark)),
      Shadow::default(),
    ]
  }
}

fn drop(y: f32, blur: f32, color: u32) -> Shadow {
  Shadow {
    blur,
    color: Color::srgba(color),
    y,
    ..Shadow::default()
  }
}

pub(crate) fn overlay(dark: bool) -> [Shadow; 4] {
  if dark {
    [
      drop(16.0, 32.0, 0x0000_0080),
      drop(8.0, 16.0, 0x0000_004d),
      ring(color::LINE_STRONG.resolve(dark)),
      top(),
    ]
  } else {
    [
      drop(16.0, 32.0, 0x0000_0014),
      drop(8.0, 16.0, 0x0000_0014),
      ring(color::LINE_STRONG.resolve(dark)),
      Shadow::default(),
    ]
  }
}

pub(crate) fn pop(dark: bool) -> [Shadow; 4] {
  if dark {
    [
      drop(12.0, 24.0, 0x0000_0066),
      drop(6.0, 12.0, 0x0000_004d),
      ring(color::LINE_STRONG.resolve(dark)),
      top(),
    ]
  } else {
    [
      drop(12.0, 24.0, 0x0000_000f),
      drop(6.0, 12.0, 0x0000_0014),
      ring(color::LINE_STRONG.resolve(dark)),
      Shadow::default(),
    ]
  }
}

#[cfg(test)]
pub(crate) fn press(dark: bool) -> [Shadow; 1] {
  [Shadow {
    inset: true,
    ..drop(1.0, 0.0, if dark { 0x0000_0033 } else { 0x0000_0014 })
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

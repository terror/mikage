use super::*;

const COLORS: [Swatch; 16] = [
  Swatch::new(0x0000_00ff, 0x0000_00ff),
  Swatch::new(0xcd31_31ff, 0xcd31_31ff),
  Swatch::new(0x0dbc_79ff, 0x107c_10ff),
  Swatch::new(0xe5e5_10ff, 0x9498_00ff),
  Swatch::new(0x2472_c8ff, 0x0451_a5ff),
  Swatch::new(0xbc3f_bcff, 0xbc05_bcff),
  Swatch::new(0x11a8_cdff, 0x0598_bcff),
  Swatch::new(0xe5e5_e5ff, 0x5555_55ff),
  Swatch::new(0x6666_66ff, 0x6666_66ff),
  Swatch::new(0xf14c_4cff, 0xcd31_31ff),
  Swatch::new(0x23d1_8bff, 0x14ce_14ff),
  Swatch::new(0xf5f5_43ff, 0xb5ba_00ff),
  Swatch::new(0x3b8e_eaff, 0x0451_a5ff),
  Swatch::new(0xd670_d6ff, 0xbc05_bcff),
  Swatch::new(0x29b8_dbff, 0x0598_bcff),
  Swatch::new(0xe5e5_e5ff, 0xa5a5_a5ff),
];

const CURSOR: Swatch = Swatch::new(0xb4cb_ffff, 0x2638_4eff);

pub(crate) struct Ansi {
  pub(crate) colors: [Color; 16],
  pub(crate) cursor: Color,
}

impl Ansi {
  pub(crate) fn new(p: &Palette, syntax: &SyntaxTheme) -> Self {
    let hues = [
      p.danger,
      p.diff_add,
      p.signal_connecting,
      syntax.color(Syntax::Function),
      syntax.color(Syntax::Keyword),
      syntax.color(Syntax::Type),
    ];

    let [red, green, yellow, blue, magenta, cyan] = hues;

    let bright = hues.map(|hue| hue.mix(p.ink_strong, 0.25));

    let [bright_red, bright_green, bright_yellow, ..] = bright;

    let [.., bright_blue, bright_magenta, bright_cyan] = bright;

    let [black, white, bright_white] = match p.tone {
      Tone::Dark => [p.surface_soft, p.ink, p.ink_strong],
      Tone::Light => [p.ink_strong, p.ink_secondary, p.ink_disabled],
    };

    Self {
      colors: [
        black,
        red,
        green,
        yellow,
        blue,
        magenta,
        cyan,
        white,
        p.ink_tertiary,
        bright_red,
        bright_green,
        bright_yellow,
        bright_blue,
        bright_magenta,
        bright_cyan,
        bright_white,
      ],
      cursor: p.primary,
    }
  }

  pub(crate) fn tokens(tone: Tone) -> Self {
    Self {
      colors: COLORS.map(|swatch| swatch.resolve(tone.dark())),
      cursor: CURSOR.resolve(tone.dark()),
    }
  }
}

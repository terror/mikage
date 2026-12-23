use super::*;

pub(crate) struct Look {
  pub(crate) ansi: Ansi,
  pub(crate) kit: Kit,
  pub(crate) palette: Palette,
  pub(crate) syntax: SyntaxTheme,
}

impl Look {
  pub(crate) fn new(seed: &Seed) -> Self {
    let palette = seed.palette();

    let kit = kit::build(&palette);

    let syntax = syntax::lean(&syntax::build(&palette, &kit), &palette);

    Self {
      ansi: Ansi::new(&palette, &syntax),
      kit,
      palette,
      syntax,
    }
  }

  pub(crate) fn tokens(tone: Tone) -> Self {
    let palette = Palette::tokens(tone);

    let kit = kit::build(&palette);

    Self {
      ansi: Ansi::tokens(tone),
      syntax: syntax::build(&palette, &kit),
      kit,
      palette,
    }
  }
}

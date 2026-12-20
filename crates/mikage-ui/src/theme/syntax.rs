use super::*;

pub(crate) fn get(dark: bool) -> SyntaxTheme {
  static DARK: OnceLock<SyntaxTheme> = OnceLock::new();
  static LIGHT: OnceLock<SyntaxTheme> = OnceLock::new();

  *(if dark { &DARK } else { &LIGHT }).get_or_init(|| build(dark))
}

fn build(dark: bool) -> SyntaxTheme {
  let p = Palette::get(dark);

  SyntaxTheme::from_kit(kit::get(dark))
    .with(Syntax::Deleted, p.diff_del)
    .with(Syntax::Inserted, p.diff_add)
}

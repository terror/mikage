use super::*;

pub(crate) fn get(dark: bool) -> SyntaxTheme {
  static DARK: OnceLock<SyntaxTheme> = OnceLock::new();
  static LIGHT: OnceLock<SyntaxTheme> = OnceLock::new();

  *(if dark { &DARK } else { &LIGHT }).get_or_init(|| build(dark))
}

fn build(dark: bool) -> SyntaxTheme {
  let p = Palette::get(dark);

  [
    (Syntax::Attribute, p.ink),
    (Syntax::Comment, p.ink_tertiary),
    (Syntax::Deleted, p.ink_tertiary),
    (Syntax::Function, p.ink),
    (Syntax::Heading, p.ink),
    (Syntax::Inserted, p.ink),
    (Syntax::Keyword, p.ink_strong),
    (Syntax::Link, p.ink),
    (Syntax::Number, p.ink_secondary),
    (Syntax::Operator, p.ink),
    (Syntax::Parameter, p.ink),
    (Syntax::Property, p.ink),
    (Syntax::Punctuation, p.ink),
    (Syntax::Regex, p.ink),
    (Syntax::String, p.ink_secondary),
    (Syntax::Type, p.ink),
    (Syntax::Variable, p.ink),
  ]
  .into_iter()
  .fold(
    SyntaxTheme::from_kit(kit::get(dark)),
    |theme, (kind, color)| theme.with(kind, color),
  )
  .with_weight(Syntax::Keyword, 600.0)
}

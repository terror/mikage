use super::*;

pub(crate) const HUES: [Syntax; 11] = [
  Syntax::Attribute,
  Syntax::Function,
  Syntax::Heading,
  Syntax::Keyword,
  Syntax::Link,
  Syntax::Number,
  Syntax::Property,
  Syntax::Regex,
  Syntax::String,
  Syntax::Type,
  Syntax::Variable,
];

pub(crate) fn build(p: &Palette, kit: &Kit) -> SyntaxTheme {
  SyntaxTheme::from_kit(kit)
    .with(Syntax::Deleted, p.diff_del)
    .with(Syntax::Inserted, p.diff_add)
}

pub(crate) fn lean(syntax: &SyntaxTheme, p: &Palette) -> SyntaxTheme {
  HUES.into_iter().fold(*syntax, |syntax, kind| {
    syntax.with(
      kind,
      rune_kit::legible_on_all(
        syntax.color(kind).mix(p.link, 0.2),
        &[p.bg_page, p.surface_recessed],
        4.5,
      ),
    )
  })
}

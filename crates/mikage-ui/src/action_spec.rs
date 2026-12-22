use super::*;

pub(crate) struct ActionSpec {
  pub(crate) area: Area,
  pub(crate) chords: &'static [Chord],
  pub(crate) glyph: &'static Icon,
  pub(crate) page: Option<Page>,
  pub(crate) title: &'static str,
}

impl ActionSpec {
  pub(crate) fn chords(self, chords: &'static [Chord]) -> Self {
    Self { chords, ..self }
  }

  pub(crate) fn new(
    area: Area,
    glyph: &'static Icon,
    title: &'static str,
  ) -> Self {
    Self {
      area,
      chords: &[],
      glyph,
      page: None,
      title,
    }
  }

  pub(crate) fn page(self, page: Page) -> Self {
    Self {
      page: Some(page),
      ..self
    }
  }
}

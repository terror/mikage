use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Binding {
  Default,
  Key(Chord),
  Unassigned,
}

impl Binding {
  pub(crate) fn chords(self, action: Action) -> Vec<Chord> {
    match self {
      Self::Default => action.spec().chords.to_vec(),
      Self::Key(chord) => vec![chord],
      Self::Unassigned => Vec::new(),
    }
  }
}

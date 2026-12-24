use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Refusal {
  App(Chord),
  Shape,
  System(Chord),
  Unreadable(Chord),
}

impl Display for Refusal {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::App(chord) => {
        write!(f, "{} is reserved by mikage.", chord.keys().concat())
      }
      Self::Shape => {
        write!(
          f,
          "A shortcut is ⌘ with a letter, digit or symbol, or a function key.",
        )
      }
      Self::System(chord) => {
        write!(f, "{} is reserved by the system.", chord.keys().concat())
      }
      Self::Unreadable(chord) => {
        write!(
          f,
          "{} cannot be saved as a shortcut.",
          chord.keys().concat()
        )
      }
    }
  }
}

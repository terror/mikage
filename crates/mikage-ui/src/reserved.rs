use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reserved {
  Edit,
  Menu,
  NextMatch,
  PasteInline,
  PreviousMatch,
  Thread,
  Undo,
}

impl Reserved {
  pub(crate) const ALL: [Self; 7] = all![
    Self::Edit,
    Self::Menu,
    Self::NextMatch,
    Self::PasteInline,
    Self::PreviousMatch,
    Self::Thread,
    Self::Undo,
  ];

  pub(crate) fn chords(self) -> &'static [Chord] {
    match self {
      Self::Edit => {
        const {
          &[
            Chord::command('a'),
            Chord::command('c'),
            Chord::command('v'),
            Chord::command('x'),
            Chord::command('z').shift(),
          ]
        }
      }
      Self::Menu => const { &[Chord::function(10).shift()] },
      Self::NextMatch => const { &[Chord::command('g')] },
      Self::PasteInline => const { &[Chord::command('v').shift()] },
      Self::PreviousMatch => const { &[Chord::command('g').shift()] },
      Self::Thread => {
        const {
          &[
            Chord::command('1'),
            Chord::command('2'),
            Chord::command('3'),
            Chord::command('4'),
            Chord::command('5'),
            Chord::command('6'),
            Chord::command('7'),
            Chord::command('8'),
            Chord::command('9'),
          ]
        }
      }
      Self::Undo => const { &[Chord::command('z')] },
    }
  }

  pub(crate) fn of(chord: Chord) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|reserved| reserved.chords().contains(&chord))
  }
}

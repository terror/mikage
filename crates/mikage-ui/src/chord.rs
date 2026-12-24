use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Chord {
  alt: bool,
  ctrl: bool,
  pub(crate) key: Stroke,
  shift: bool,
}

impl Chord {
  pub(crate) const fn alt(self) -> Self {
    Self { alt: true, ..self }
  }

  pub(crate) fn bare(mods: Mods) -> bool {
    let ctrl = mods.ctrl && KeyPlatform::current() == KeyPlatform::Mac;

    mods.cmd && !mods.alt && !ctrl && !mods.shift
  }

  pub(crate) const fn command(key: char) -> Self {
    Self {
      alt: false,
      ctrl: false,
      key: Stroke::Command(key),
      shift: false,
    }
  }

  #[cfg(test)]
  pub(crate) const fn ctrl(self) -> Self {
    Self { ctrl: true, ..self }
  }

  pub(crate) const fn function(number: u8) -> Self {
    Self {
      alt: false,
      ctrl: false,
      key: Stroke::Function(number),
      shift: false,
    }
  }

  pub(crate) fn held(mods: Mods, key: Stroke) -> Self {
    Self {
      alt: mods.alt,
      ctrl: mods.ctrl && KeyPlatform::current() == KeyPlatform::Mac,
      key: if mods.shift { key.unshifted() } else { key },
      shift: mods.shift,
    }
  }

  pub(crate) fn keys(self) -> Vec<String> {
    [
      (self.ctrl, "⌃"),
      (self.alt, "⌥"),
      (self.shift, "⇧"),
      (matches!(self.key, Stroke::Command(_)), "⌘"),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .map(|(_, key)| key.to_owned())
    .chain([self.key.cap()])
    .collect()
  }

  #[cfg(test)]
  pub(crate) fn mods(self) -> Mods {
    Mods {
      alt: self.alt,
      cmd: matches!(self.key, Stroke::Command(_)),
      ctrl: self.ctrl,
      shift: self.shift,
      ..Mods::default()
    }
  }

  pub(crate) fn of(event: &KeyEvent) -> Option<Self> {
    let mods = event.mods;

    match event.key {
      Key::Command(key) if mods.cmd || !mods.alt => {
        Some(Self::held(mods, Stroke::Command(key)))
      }
      Key::Function(number) if !mods.cmd => {
        Some(Self::held(mods, Stroke::Function(number)))
      }
      _ => None,
    }
  }

  pub(crate) fn refusal(self) -> Option<Refusal> {
    match (self.key, self.ctrl, self.alt, self.shift) {
      (Stroke::Command('\t' | ' ' | '`' | 'q'), ..)
      | (Stroke::Command('f'), true, false, false)
      | (Stroke::Command('h'), false, _, false)
      | (
        Stroke::Command('m' | 'w') | Stroke::Function(11),
        false,
        false,
        false,
      )
      | (Stroke::Function(_), true, ..) => Some(Refusal::System(self)),
      (
        Stroke::Command('1'..='9' | 'a' | 'c' | 'g' | 'v' | 'x' | 'z'),
        false,
        false,
        false,
      )
      | (
        Stroke::Command('g' | 'v' | 'z') | Stroke::Function(10),
        false,
        false,
        true,
      ) => Some(Refusal::App(self)),
      _ => self
        .shortcut()
        .is_none()
        .then_some(Refusal::Unreadable(self)),
    }
  }

  pub(crate) const fn shift(self) -> Self {
    Self {
      shift: true,
      ..self
    }
  }

  pub(crate) fn shortcut(self) -> Option<Shortcut> {
    self.to_string().parse::<Shortcut>().ok()
  }
}

impl Display for Chord {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    let ctrl = if self.ctrl { "ctrl+" } else { "" };

    let alt = if self.alt { "alt+" } else { "" };

    let shift = if self.shift { "shift+" } else { "" };

    let command = match self.key {
      Stroke::Command(_) => "mod+",
      Stroke::Function(_) => "",
    };

    write!(f, "{command}{ctrl}{alt}{shift}{}", self.key)
  }
}

#[cfg(not(target_arch = "wasm32"))]
impl FromStr for Chord {
  type Err = Error;

  fn from_str(text: &str) -> Result<Self> {
    let context = error::Shortcut { text };

    let (modifiers, key) = match text.rsplit_once('+') {
      Some((modifiers, key)) => {
        (modifiers.split('+').collect::<Vec<&str>>(), key)
      }
      None => (Vec::new(), text),
    };

    let held = |name: &str| {
      modifiers
        .iter()
        .filter(|modifier| **modifier == name)
        .count()
    };

    let key = Stroke::parse(key).context(context)?;

    let chord = Self {
      alt: held("alt") == 1,
      ctrl: held("ctrl") == 1,
      key,
      shift: held("shift") == 1,
    };

    let command = match key {
      Stroke::Command(_) => 1,
      Stroke::Function(_) => 0,
    };

    ensure!(
      held("mod") == command
        && modifiers.iter().all(|modifier| {
          held(modifier) == 1
            && ["alt", "ctrl", "mod", "shift"].contains(modifier)
        })
        && chord.shortcut().is_some(),
      context,
    );

    Ok(chord)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parse() {
    #[track_caller]
    fn case(text: &str, expected: Chord) {
      assert_eq!(text.parse::<Chord>().unwrap(), expected);
    }

    #[track_caller]
    fn error(text: &str) {
      assert_eq!(
        text.parse::<Chord>().unwrap_err().to_string(),
        format!("`{text}` is not a shortcut like `mod+shift+k`"),
      );
    }

    case("mod+k", Chord::command('k'));
    case("shift+mod+K", Chord::command('k').shift());
    case("mod+ctrl+alt+,", Chord::command(',').ctrl().alt());
    case("mod+shift+[", Chord::command('[').shift());
    case("f2", Chord::function(2));
    case("shift+F12", Chord::function(12).shift());

    error("k");
    error("f25");
    error("mod+f2");
    error("cmd+k");
    error("mod+mod+k");
    error("mod+foo+k");
    error("mod+foo");
    error("mod+");
  }

  #[test]
  fn refusal() {
    #[track_caller]
    fn case(chord: Chord, expected: Option<Refusal>) {
      assert_eq!(chord.refusal(), expected);
    }

    let (close, copy, quit) = (
      Chord::command('w'),
      Chord::command('c'),
      Chord::command('q'),
    );

    let full_screen = Chord::command('f').ctrl();

    case(close, Some(Refusal::System(close)));
    case(close.shift(), None);
    case(full_screen, Some(Refusal::System(full_screen)));

    case(copy, Some(Refusal::App(copy)));
    case(copy.shift(), None);
    case(quit, Some(Refusal::System(quit)));
    case(quit.shift(), Some(Refusal::System(quit.shift())));
    case(Chord::command('e'), None);

    let menu = Chord::function(10).shift();

    case(menu, Some(Refusal::App(menu)));
    case(Chord::function(2), None);

    for key in ['+', 'ö'] {
      let chord = Chord::command(key);

      case(chord, Some(Refusal::Unreadable(chord)));
    }
  }

  #[test]
  fn shifted() {
    #[track_caller]
    fn case(key: Key, mods: Mods, expected: Option<Chord>) {
      assert_eq!(Chord::of(&KeyEvent { key, mods }), expected);
    }

    let command = Mods {
      cmd: true,
      ..Mods::default()
    };

    let shift = Mods {
      shift: true,
      ..Mods::default()
    };

    case(
      Key::Command('{'),
      Mods {
        shift: true,
        ..command
      },
      Some(Chord::command('[').shift()),
    );
    case(Key::Command('['), command, Some(Chord::command('[')));
    case(Key::Function(2), shift, Some(Chord::function(2).shift()));
    case(Key::Function(2), command, None);
    case(Key::Enter, command, None);
  }
}

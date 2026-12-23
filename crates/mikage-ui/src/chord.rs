use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Chord {
  alt: bool,
  ctrl: bool,
  pub(crate) key: char,
  shift: bool,
}

impl Chord {
  pub(crate) const fn alt(self) -> Self {
    Self { alt: true, ..self }
  }

  pub(crate) const fn command(key: char) -> Self {
    Self {
      alt: false,
      ctrl: false,
      key,
      shift: false,
    }
  }

  #[cfg(test)]
  pub(crate) const fn ctrl(self) -> Self {
    Self { ctrl: true, ..self }
  }

  pub(crate) fn held(mods: Mods, key: char) -> Self {
    Self {
      alt: mods.alt,
      ctrl: mods.ctrl && KeyPlatform::current() == KeyPlatform::Mac,
      key,
      shift: mods.shift,
    }
  }

  pub(crate) fn keys(self) -> Vec<String> {
    [
      (self.ctrl, "⌃"),
      (self.alt, "⌥"),
      (self.shift, "⇧"),
      (true, "⌘"),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .map(|(_, key)| key.to_owned())
    .chain([self.key.to_uppercase().to_string()])
    .collect()
  }

  #[cfg(test)]
  pub(crate) fn mods(self) -> Mods {
    Mods {
      alt: self.alt,
      cmd: true,
      ctrl: self.ctrl,
      shift: self.shift,
      ..Mods::default()
    }
  }

  pub(crate) fn of(event: &KeyEvent) -> Option<Self> {
    let Key::Command(key) = event.key else {
      return None;
    };

    let mods = event.mods;

    (mods.cmd || !mods.alt).then(|| Self::held(mods, key))
  }

  pub(crate) fn refusal(self) -> Option<Refusal> {
    match (self.key, self.ctrl, self.alt, self.shift) {
      ('\t' | ' ' | '`' | 'q', ..)
      | ('f', true, false, false)
      | ('h', false, _, false)
      | ('m' | 'w', false, false, false) => Some(Refusal::System(self)),
      ('1'..='9' | 'a' | 'c' | 'g' | 'v' | 'x' | 'z', false, false, false)
      | ('g' | 'v' | 'z', false, false, true) => Some(Refusal::App(self)),
      _ => None,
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

    write!(f, "mod+{ctrl}{alt}{shift}{}", self.key)
  }
}

#[cfg(not(target_arch = "wasm32"))]
impl FromStr for Chord {
  type Err = Error;

  fn from_str(text: &str) -> Result<Self> {
    let context = error::Shortcut { text };

    let (modifiers, key) = text.rsplit_once('+').context(context)?;

    let modifiers = modifiers.split('+').collect::<Vec<&str>>();

    let held = |name: &str| {
      modifiers
        .iter()
        .filter(|modifier| **modifier == name)
        .count()
    };

    let mut keys = key.chars();

    let (Some(key), None) = (keys.next(), keys.next()) else {
      return context.fail();
    };

    let chord = Self {
      alt: held("alt") == 1,
      ctrl: held("ctrl") == 1,
      key: key.to_ascii_lowercase(),
      shift: held("shift") == 1,
    };

    ensure!(
      held("mod") == 1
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

    error("k");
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
  }
}

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Chord {
  alt: bool,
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
      key,
      shift: false,
    }
  }

  pub(crate) fn held(mods: Mods, key: char) -> Self {
    Self {
      alt: mods.alt,
      key,
      shift: mods.shift,
    }
  }

  pub(crate) fn keys(self) -> Vec<String> {
    [(self.alt, "⌥"), (self.shift, "⇧"), (true, "⌘")]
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

  pub(crate) const fn shift(self) -> Self {
    Self {
      shift: true,
      ..self
    }
  }

  pub(crate) fn shortcut(self) -> Shortcut {
    let alt = if self.alt { "alt+" } else { "" };

    let shift = if self.shift { "shift+" } else { "" };

    format!("mod+{alt}{shift}{}", self.key)
      .parse::<Shortcut>()
      .unwrap()
  }
}

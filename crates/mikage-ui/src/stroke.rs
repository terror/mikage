use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Stroke {
  Command(char),
  Function(u8),
}

impl Stroke {
  const PLAIN: &str = "`1234567890-=[]\\;',./";

  const SHIFTED: &str = "~!@#$%^&*()_+{}|:\"<>?";

  pub(crate) fn cap(self) -> String {
    match self {
      Self::Command(key) => key.to_uppercase().to_string(),
      Self::Function(number) => format!("F{number}"),
    }
  }

  #[cfg(test)]
  pub(crate) fn key(self) -> Key {
    match self {
      Self::Command(key) => Key::Command(key),
      Self::Function(number) => Key::Function(number),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn parse(text: &str) -> Option<Self> {
    let mut keys = text.chars();

    match (keys.next(), keys.next()) {
      (Some(key), None) => Some(Self::Command(key.to_ascii_lowercase())),
      (Some('f' | 'F'), Some(_)) => text[1..]
        .parse::<u8>()
        .ok()
        .filter(|number| (1..=24).contains(number))
        .map(Self::Function),
      _ => None,
    }
  }

  pub(crate) fn unshifted(self) -> Self {
    match self {
      Self::Command(key) => Self::Command(
        Self::SHIFTED
          .chars()
          .zip(Self::PLAIN.chars())
          .find(|(shifted, _)| *shifted == key)
          .map_or(key, |(_, plain)| plain),
      ),
      Self::Function(_) => self,
    }
  }
}

impl Display for Stroke {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Command(key) => write!(f, "{key}"),
      Self::Function(number) => write!(f, "f{number}"),
    }
  }
}

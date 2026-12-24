use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Hash, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Tone {
  Dark,
  Light,
}

impl Tone {
  pub(crate) const ALL: [Self; 2] = all![Self::Light, Self::Dark];

  pub(crate) fn dark(self) -> bool {
    self == Self::Dark
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Dark => "Dark",
      Self::Light => "Light",
    }
  }

  pub(crate) fn of(dark: bool) -> Self {
    if dark { Self::Dark } else { Self::Light }
  }
}

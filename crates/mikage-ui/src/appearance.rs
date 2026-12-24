use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Appearance {
  Dark,
  Light,
  System,
}

impl Appearance {
  pub(crate) const ALL: [Self; 3] = all![Self::System, Self::Light, Self::Dark];

  pub(crate) fn dark(self, system: bool) -> bool {
    match self {
      Self::Dark => true,
      Self::Light => false,
      Self::System => system,
    }
  }

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Dark => &component::glyph::MOON,
      Self::Light => &component::glyph::SUN,
      Self::System => &component::glyph::MONITOR,
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Dark => "Dark",
      Self::Light => "Light",
      Self::System => "System",
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn dark() {
    #[track_caller]
    fn case(appearance: Appearance, system: bool, expected: bool) {
      assert_eq!(appearance.dark(system), expected);
    }

    case(Appearance::Dark, false, true);
    case(Appearance::Light, true, false);
    case(Appearance::System, false, false);
    case(Appearance::System, true, true);
  }
}

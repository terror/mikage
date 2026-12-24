use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum TextSize {
  Large,
  Larger,
  Largest,
  #[default]
  Medium,
  Small,
  Smaller,
}

impl TextSize {
  pub(crate) const ALL: [Self; 6] = all![
    Self::Smaller,
    Self::Small,
    Self::Medium,
    Self::Large,
    Self::Larger,
    Self::Largest,
  ];

  pub(crate) fn name(self) -> String {
    format!("{}%", self.percent())
  }

  fn percent(self) -> u8 {
    match self {
      Self::Large => 110,
      Self::Larger => 125,
      Self::Largest => 150,
      Self::Medium => 100,
      Self::Small => 90,
      Self::Smaller => 80,
    }
  }

  pub(crate) fn step(self, larger: bool) -> Option<Self> {
    let index = Self::ALL.iter().position(|size| *size == self)?;

    let index = if larger {
      index.checked_add(1)?
    } else {
      index.checked_sub(1)?
    };

    Self::ALL.get(index).copied()
  }

  pub(crate) fn titlebar(self) -> Titlebar {
    let height = header::HEIGHT * self.zoom();

    Titlebar::new(height)
      .traffic_lights(20.0, (height - Chrome::TRAFFIC_LIGHT) / 2.0)
  }

  pub(crate) fn zoom(self) -> f32 {
    f32::from(self.percent()) / 100.0
  }
}

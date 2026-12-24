use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum FollowUp {
  Queue,
  #[default]
  Steer,
}

impl FollowUp {
  pub(crate) const ALL: [Self; 2] = all![Self::Steer, Self::Queue];

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Queue => "Queue",
      Self::Steer => "Steer",
    }
  }

  pub(crate) fn opposite(self) -> Self {
    match self {
      Self::Queue => Self::Steer,
      Self::Steer => Self::Queue,
    }
  }
}

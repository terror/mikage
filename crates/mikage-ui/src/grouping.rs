use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Grouping {
  Flat,
  Project,
}

impl Grouping {
  pub(crate) const ALL: [Self; 2] = all![Self::Project, Self::Flat];

  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Flat => "flat",
      Self::Project => "project",
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Flat => "None",
      Self::Project => "By project",
    }
  }

  pub(crate) fn toggle(self) -> Self {
    match self {
      Self::Flat => Self::Project,
      Self::Project => Self::Flat,
    }
  }
}

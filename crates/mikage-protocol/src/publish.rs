use super::*;

#[derive(Clone, Copy, Debug, Deserialize, EnumIter, PartialEq, Serialize)]
#[serde(from = "Flags", into = "Flags")]
pub enum Publish {
  Commit,
  PullRequest,
  Push,
}

impl From<Flags> for Publish {
  fn from(flags: Flags) -> Self {
    match flags {
      Flags { pr: true, .. } => Self::PullRequest,
      Flags { push: true, .. } => Self::Push,
      Flags { .. } => Self::Commit,
    }
  }
}

#[derive(Deserialize, Serialize)]
struct Flags {
  #[serde(default, skip_serializing_if = "std::ops::Not::not")]
  pr: bool,
  push: bool,
}

impl From<Publish> for Flags {
  fn from(publish: Publish) -> Self {
    Self {
      pr: publish == Publish::PullRequest,
      push: publish != Publish::Commit,
    }
  }
}

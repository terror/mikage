use super::*;

#[derive(Debug)]
pub(crate) enum Popover {
  Branches(BranchPicker),
  Git,
  Permissions,
  Picker(Picker),
  Placement,
}

impl Popover {
  pub(crate) fn host(&self) -> Host {
    match self {
      Self::Branches(_) | Self::Git => Host::Details,
      Self::Permissions | Self::Picker(_) => Host::Composer,
      Self::Placement => Host::Hero,
    }
  }
}

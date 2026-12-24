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
      Self::Permissions => Host::Composer,
      Self::Picker(picker) => Host::Picker(picker.at),
      Self::Placement => Host::Hero,
    }
  }

  pub(crate) fn layer(&self) -> Layer {
    match self {
      Self::Branches(_) | Self::Picker(_) => Layer::Picker,
      Self::Git | Self::Permissions | Self::Placement => Layer::Popover,
    }
  }
}

use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Updates {
  Checked,
  Checking,
  Downloading {
    percent: Option<u8>,
    version: Version,
  },
  #[default]
  Idle,
  Ready(Version),
  Refused(String),
  Restarting(Version),
}

impl Updates {
  pub(crate) fn installing(&self) -> bool {
    match self {
      Self::Downloading { .. } | Self::Ready(_) | Self::Restarting(_) => true,
      Self::Checked | Self::Checking | Self::Idle | Self::Refused(_) => false,
    }
  }
}

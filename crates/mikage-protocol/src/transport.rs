use super::*;

#[derive(Clone, Copy, Debug, IntoStaticStr, PartialEq)]
#[strum(serialize_all = "kebab-case")]
pub enum Transport {
  File,
  Git,
  Https,
  Ssh,
}

impl Transport {
  pub const REMOTE: &[Self] = &[Self::Git, Self::Https, Self::Ssh];
}

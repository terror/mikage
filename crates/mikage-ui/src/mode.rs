#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Mode {
  Demo,
  Live,
  Scene,
}

#[cfg(not(target_arch = "wasm32"))]
impl Mode {
  pub(crate) fn saves(self) -> bool {
    match self {
      Self::Demo | Self::Scene => false,
      Self::Live => true,
    }
  }
}

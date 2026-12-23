use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Folders {
  pub(crate) config: Utf8PathBuf,
  pub(crate) data: Utf8PathBuf,
}

#[cfg(not(target_arch = "wasm32"))]
impl Folders {
  pub(crate) fn locate() -> Result<Self> {
    Ok(Self {
      config: Preferences::directory()?,
      data: mikage_client::data_dir()?,
    })
  }
}

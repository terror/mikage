use super::*;

#[derive(Default)]
pub(crate) struct PaletteRow {
  pub(crate) detail: Option<El>,
  pub(crate) inline: Option<String>,
  pub(crate) keys: Vec<String>,
  pub(crate) leading: Option<El>,
  pub(crate) title: String,
  pub(crate) trailing: Option<El>,
}

use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum AttachmentError {
  #[snafu(display("attachment `{path}` is not an absolute file path"))]
  Relative { path: Utf8PathBuf },
}

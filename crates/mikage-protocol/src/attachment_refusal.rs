use super::*;

#[derive(Clone, Debug, PartialEq, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum AttachmentRefusal {
  #[snafu(display(
    "You can attach up to {} files per message.",
    Attachment::LIMIT
  ))]
  Count,
  #[snafu(display("'{name}' is empty or could not be read."))]
  Empty { name: String },
  #[snafu(display(
    "'{name}' exceeds the {} attachment limit.",
    Self::size(*limit)
  ))]
  Size { limit: u64, name: String },
  #[snafu(display(
    "Images can total up to {} MiB per message. Use smaller images or send \
     fewer at once.",
    Attachment::IMAGES >> 20
  ))]
  Total,
  #[snafu(display(
    "'{name}' is not a supported image type. Attach GIF, JPEG, PNG, or WebP \
     images."
  ))]
  Type { name: String },
}

impl AttachmentRefusal {
  fn size(bytes: u64) -> String {
    if bytes.is_multiple_of(1 << 30) {
      format!("{} GB", bytes >> 30)
    } else {
      format!("{} MB", bytes >> 20)
    }
  }
}

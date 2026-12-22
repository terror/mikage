use super::*;

pub(crate) struct PastedText<'a>(pub(crate) &'a str);

impl PastedText<'_> {
  const DIRECTORY: &'static str = "attachments";

  const FILE: &'static str = "pasted-text.txt";

  pub(crate) const LARGE: usize = 32 * 1024;

  pub(crate) fn is_large(&self) -> bool {
    self.0.len() >= Self::LARGE
  }

  pub(crate) fn notice(&self) -> String {
    format!(
      "Large paste attached as {} · {} · Use ⌘⇧V to keep a large paste inline.",
      Self::FILE,
      Bytes(self.0.len() as u64),
    )
  }

  pub(crate) fn save(&self, data: &Utf8Path) -> Result<Attachment> {
    let directory = data
      .join(Self::DIRECTORY)
      .join(AttachmentId::generate().to_string());

    let path = directory.join(Self::FILE);

    std::fs::create_dir_all(&directory)
      .and_then(|()| std::fs::write(&path, self.0))
      .context(error::PasteWrite { path: &path })?;

    Ok(path.as_str().parse::<Attachment>()?)
  }
}

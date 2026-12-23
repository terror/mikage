use super::*;

pub(crate) struct Attachments {
  lease: File,
  path: Utf8PathBuf,
}

impl Attachments {
  const DIRECTORY: &'static str = "attachments";

  const KEPT: i64 = 24 * 60 * 60 * 1000;

  pub(crate) fn load() -> Result<Self> {
    Self::open(&mikage_client::data_dir()?)
  }

  pub(crate) fn open(data: &Utf8Path) -> Result<Self> {
    let path = data.join(Self::DIRECTORY);

    let lease = std::fs::create_dir_all(&path)
      .and_then(|()| File::open(&path))
      .and_then(|lease| lease.lock_shared().map(|()| lease))
      .context(error::AttachmentsOpen { path: &path })?;

    Ok(Self { lease, path })
  }

  fn remove(&self, now: i64, used: &[Attachment]) -> io::Result<()> {
    let used = used
      .iter()
      .flat_map(|attachment| attachment.path().iter())
      .collect::<HashSet<&str>>();

    for entry in self.path.read_dir_utf8()? {
      let entry = entry?;

      let name = entry.file_name();

      let expired = name
        .parse::<AttachmentId>()
        .ok()
        .and_then(|id| id.unix_ms())
        .is_some_and(|at| now - at >= Self::KEPT);

      if expired && !used.contains(name) && entry.file_type()?.is_dir() {
        std::fs::remove_dir_all(entry.path())?;
      }
    }

    Ok(())
  }

  pub(crate) fn save(&self, name: &str, contents: &[u8]) -> Result<Attachment> {
    let directory = self.path.join(AttachmentId::generate().to_string());

    let path = directory.join(name);

    std::fs::create_dir_all(&directory)
      .and_then(|()| std::fs::write(&path, contents))
      .context(error::PasteWrite { path: &self.path })?;

    Ok(path.as_str().parse::<Attachment>()?)
  }

  pub(crate) fn sweep(
    &self,
    now: i64,
    used: impl FnOnce() -> Result<Vec<Attachment>>,
  ) -> Result {
    let context = error::AttachmentsSweep { path: &self.path };

    self.lease.unlock().context(context)?;

    let result = match self.lease.try_lock() {
      Err(TryLockError::Error(source)) => Err(source).context(context),
      Err(TryLockError::WouldBlock) => Ok(()),
      Ok(()) => {
        used().and_then(|used| self.remove(now, &used).context(context))
      }
    };

    self
      .lease
      .unlock()
      .and_then(|()| self.lease.lock_shared())
      .context(context)?;

    result
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sweep() {
    let dir = tempfile::tempdir().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let attachments = Attachments::open(data).unwrap();

    let save = |at: u64| {
      let id = AttachmentId::generate_at(at).to_string();

      let path = attachments.path.join(&id).join("foo");

      std::fs::create_dir(path.parent().unwrap()).unwrap();

      std::fs::write(&path, "bar").unwrap();

      (id, path.as_str().parse::<Attachment>().unwrap())
    };

    let (used, attachment) = save(0);

    let (unused, _) = save(0);

    let (recent, _) = save(1);

    std::fs::create_dir(attachments.path.join("baz")).unwrap();

    let left = || {
      attachments
        .path
        .read_dir_utf8()
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_owned())
        .collect::<BTreeSet<String>>()
    };

    let sweep =
      || attachments.sweep(Attachments::KEPT, || Ok(vec![attachment.clone()]));

    let all = left();

    let other = Attachments::open(data).unwrap();

    sweep().unwrap();

    assert_eq!(left(), all);

    drop(other);

    attachments
      .sweep(Attachments::KEPT, || error::ConfigDir.fail())
      .unwrap_err();

    assert_eq!(left(), all);

    sweep().unwrap();

    assert_eq!(left(), BTreeSet::from(["baz".into(), recent, used]));

    assert!(all.contains(&unused));
  }
}

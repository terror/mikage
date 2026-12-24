use super::*;

pub struct PrivateFile<'a>(pub &'a Utf8Path);

impl PrivateFile<'_> {
  const MODE: u32 = 0o600;

  fn target(path: &Utf8Path) -> io::Result<Utf8PathBuf> {
    match (path.canonicalize_utf8(), path.read_link_utf8()) {
      (Err(error), Ok(link)) if error.kind() == io::ErrorKind::NotFound => {
        Self::target(&path.parent().unwrap_or(path).join(link))
      }
      (Err(error), Err(_)) if error.kind() == io::ErrorKind::NotFound => {
        Ok(path.into())
      }
      (target, _) => target,
    }
  }

  pub fn write(&self, contents: &str) -> io::Result<()> {
    let target = Self::target(self.0)?;

    let temporary = Utf8PathBuf::from(format!("{target}.tmp"));

    let write = || {
      let mut file = std::fs::File::options()
        .create(true)
        .mode(Self::MODE)
        .truncate(true)
        .write(true)
        .open(&temporary)?;

      file.set_permissions(std::fs::Permissions::from_mode(Self::MODE))?;

      file.write_all(contents.as_bytes())?;

      file.sync_all()?;

      std::fs::rename(&temporary, &target)
    };

    write().inspect_err(|_| {
      std::fs::remove_file(&temporary).ok();
    })
  }
}

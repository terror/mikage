use super::*;

pub(crate) trait Utf8PathExt {
  fn replace(
    &self,
    write: impl FnOnce(&mut File) -> io::Result<()>,
  ) -> io::Result<()>;

  fn target(&self) -> io::Result<Utf8PathBuf>;
}

impl Utf8PathExt for Utf8Path {
  fn replace(
    &self,
    write: impl FnOnce(&mut File) -> io::Result<()>,
  ) -> io::Result<()> {
    let target = self.target()?;

    let permissions = match File::options().write(true).open(&target) {
      Ok(file) => Some(file.metadata()?.permissions()),
      Err(error) if error.kind() == io::ErrorKind::NotFound => None,
      Err(error) => return Err(error),
    };

    let temporary =
      Utf8PathBuf::from(format!("{target}.{}.tmp", process::id()));

    let replace = || {
      let mut file = File::options()
        .create(true)
        .mode(permissions.as_ref().map_or(0o666, Permissions::mode))
        .truncate(true)
        .write(true)
        .open(&temporary)?;

      if let Some(permissions) = permissions {
        file.set_permissions(permissions)?;
      }

      write(&mut file)?;

      file.sync_all()?;

      std::fs::rename(&temporary, &target)
    };

    replace().inspect_err(|_| {
      std::fs::remove_file(&temporary).ok();
    })
  }

  fn target(&self) -> io::Result<Utf8PathBuf> {
    match (self.canonicalize_utf8(), self.read_link_utf8()) {
      (Err(error), Ok(link)) if error.kind() == io::ErrorKind::NotFound => {
        self.parent().unwrap_or(self).join(link).target()
      }
      (Err(error), Err(_)) if error.kind() == io::ErrorKind::NotFound => {
        Ok(self.into())
      }
      (target, _) => target,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::os::unix::fs::symlink, tempfile::TempDir};

  #[test]
  fn replace() {
    let dir = TempDir::new().unwrap();

    let dir = Utf8Path::from_path(dir.path()).unwrap();

    let [file, link] = ["foo", "bar"].map(|name| dir.join(name));

    symlink("foo", &link).unwrap();

    link.replace(|file| file.write_all(b"foo")).unwrap();

    std::fs::set_permissions(&file, Permissions::from_mode(0o640)).unwrap();

    link.replace(|file| file.write_all(b"bar")).unwrap();

    assert_eq!(
      link
        .replace(|file| {
          file.write_all(b"b")?;
          Err(io::ErrorKind::StorageFull.into())
        })
        .unwrap_err()
        .kind(),
      io::ErrorKind::StorageFull,
    );

    assert_eq!(std::fs::read_to_string(&file).unwrap(), "bar");

    assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o640);

    assert_eq!(link.read_link_utf8().unwrap(), "foo");

    let mut names = dir
      .read_dir_utf8()
      .unwrap()
      .map(|entry| entry.unwrap().file_name().to_owned())
      .collect::<Vec<String>>();

    names.sort();

    assert_eq!(names, ["bar", "foo"]);
  }
}

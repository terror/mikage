use super::*;

#[derive(Debug)]
pub(crate) struct Backend {
  file: File,
  inner: FileBackend,
}

impl Backend {
  pub(crate) fn open(path: &Utf8Path) -> io::Result<Self> {
    let file = File::options()
      .create(true)
      .read(true)
      .truncate(false)
      .write(true)
      .open(path)?;

    Ok(Self {
      inner: FileBackend::new(file.try_clone()?),
      file,
    })
  }
}

impl StorageBackend for Backend {
  fn close(&self) -> Result<(), BackendError> {
    self.inner.close()
  }

  fn len(&self) -> Result<u64, BackendError> {
    self.inner.len()
  }

  fn read(&self, offset: u64, out: &mut [u8]) -> Result<(), BackendError> {
    self.inner.read(offset, out)
  }

  fn set_len(&self, len: u64) -> Result<(), BackendError> {
    self.inner.set_len(len)
  }

  fn sync_data(&self) -> Result<(), BackendError> {
    rustix::fs::fsync(&self.file).map_err(io::Error::from)?;
    Ok(())
  }

  fn try_lock_range(
    &self,
    start: Bound<u64>,
    end: Bound<u64>,
  ) -> Result<bool, BackendError> {
    self.inner.try_lock_range(start, end)
  }

  fn write(&self, offset: u64, data: &[u8]) -> Result<(), BackendError> {
    self.inner.write(offset, data)
  }
}

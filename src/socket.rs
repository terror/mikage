use super::*;

pub(crate) struct Socket {
  listener: UnixListener,
  path: PathBuf,
}

impl Socket {
  pub(crate) fn bind(path: &Path) -> Result<Self> {
    if Self::stale(path) {
      fs::remove_file(path).context(error::Remove { path })?;
    }

    let listener = UnixListener::bind(path).context(error::Bind { path })?;

    fs::set_permissions(path, Permissions::from_mode(0o600))
      .context(error::Permissions { path })?;

    Ok(Self {
      listener,
      path: path.into(),
    })
  }

  fn stale(path: &Path) -> bool {
    fs::symlink_metadata(path)
      .is_ok_and(|metadata| metadata.file_type().is_socket())
      && net::UnixStream::connect(path)
        .is_err_and(|error| error.kind() == io::ErrorKind::ConnectionRefused)
  }
}

impl Drop for Socket {
  fn drop(&mut self) {
    fs::remove_file(&self.path).ok();
  }
}

impl Listener for Socket {
  type Stream = UnixStream;

  async fn accept(&self) -> Result<UnixStream> {
    let (stream, _) = self
      .listener
      .accept()
      .await
      .context(error::Accept { path: &self.path })?;

    Ok(stream)
  }
}

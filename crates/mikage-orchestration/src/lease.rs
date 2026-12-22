use super::*;

pub(crate) struct Lease {
  leases: Arc<watch::Sender<BTreeSet<Utf8PathBuf>>>,
  path: Utf8PathBuf,
}

impl Lease {
  pub(crate) fn new(
    leases: &Arc<watch::Sender<BTreeSet<Utf8PathBuf>>>,
    path: &Utf8Path,
  ) -> Option<Self> {
    leases
      .send_if_modified(|leases| leases.insert(path.into()))
      .then(|| Self {
        leases: leases.clone(),
        path: path.into(),
      })
  }

  pub(crate) fn path(&self) -> &Utf8Path {
    &self.path
  }
}

impl Drop for Lease {
  fn drop(&mut self) {
    self.leases.send_modify(|leases| {
      leases.remove(&self.path);
    });
  }
}

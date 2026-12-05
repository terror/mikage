use {
  std::{
    fs,
    os::unix::fs::symlink,
    path::PathBuf,
    process::{self, Stdio},
    thread,
    time::Duration,
  },
  tempfile::TempDir,
  tokio::time::timeout,
};

pub use {test_server::TestServer, test_tailscale::TestTailscale};

mod test_server;
mod test_tailscale;

pub async fn within<F: Future>(future: F) -> F::Output {
  timeout(Duration::from_secs(5), future).await.unwrap()
}

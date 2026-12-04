use {
  std::{
    path::PathBuf,
    process::{self, Stdio},
    thread,
    time::Duration,
  },
  tempfile::TempDir,
  tokio::time::timeout,
};

pub use test_server::TestServer;

mod test_server;

pub async fn within<F: Future>(future: F) -> F::Output {
  timeout(Duration::from_secs(5), future).await.unwrap()
}

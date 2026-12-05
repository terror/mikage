use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("failed to accept connection on `{}`", path.display()))]
  Accept {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to bind `{}`", path.display()))]
  Bind {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(transparent)]
  Daemon { source: mikage_daemon::Error },
  #[snafu(display("failed to set permissions of `{}`", path.display()))]
  Permissions {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to encode QR code"))]
  Qr {
    backtrace: Option<Backtrace>,
    source: QrError,
  },
  #[snafu(display("failed to remove `{}`", path.display()))]
  Remove {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to start runtime"))]
  Runtime {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to listen for signals"))]
  Signal {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to accept connection on `{address}`"))]
  TailnetAccept {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to bind `{address}`"))]
  TailnetBind {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(transparent)]
  Tailscale { source: mikage_tailscale::Error },
  #[snafu(transparent)]
  Tmux { source: mikage_tmux::Error },
}

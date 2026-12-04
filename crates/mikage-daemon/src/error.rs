use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(transparent)]
  Protocol { source: mikage_protocol::Error },
  #[snafu(display("daemon stopped"))]
  Stopped { backtrace: Option<Backtrace> },
  #[snafu(transparent)]
  Tmux { source: mikage_tmux::Error },
}

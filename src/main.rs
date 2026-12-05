use {
  arguments::Arguments,
  clap::Parser,
  error::Error,
  mikage_daemon::Daemon,
  mikage_tmux::Client,
  snafu::{ErrorCompat, ResultExt, Snafu},
  socket::Socket,
  std::{
    backtrace::{Backtrace, BacktraceStatus},
    fs::{self, Permissions},
    io::{self, IsTerminal},
    os::unix::{
      fs::{FileTypeExt, PermissionsExt},
      net,
    },
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
  },
  subcommand::Subcommand,
  tokio::{
    net::{UnixListener, UnixStream},
    runtime::Runtime,
    signal::{
      self,
      unix::{self, SignalKind},
    },
  },
  tracing::{Level, warn},
  tracing_subscriber::EnvFilter,
};

mod arguments;
mod error;
mod socket;
mod subcommand;

type Result<T = (), E = Error> = std::result::Result<T, E>;

fn main() -> ExitCode {
  tracing_subscriber::fmt()
    .with_ansi(io::stderr().is_terminal())
    .with_env_filter(
      EnvFilter::builder()
        .with_default_directive(Level::INFO.into())
        .from_env_lossy(),
    )
    .with_writer(io::stderr)
    .init();

  if let Err(error) = Arguments::parse().run() {
    eprintln!("error: {error}");

    let causes = error.iter_chain().skip(1).collect::<Vec<_>>();

    for (i, cause) in causes.iter().enumerate() {
      eprintln!(
        "       {}─ {cause}",
        if i == causes.len() - 1 { '└' } else { '├' }
      );
    }

    if let Some(backtrace) = ErrorCompat::backtrace(&error)
      && backtrace.status() == BacktraceStatus::Captured
    {
      eprintln!();
      eprintln!("backtrace:");
      eprintln!("{backtrace}");
    }

    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}

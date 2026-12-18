use {
  self::{arguments::Arguments, error::Error, subcommand::Subcommand},
  camino::{Utf8Path, Utf8PathBuf},
  clap::Parser,
  mikage_protocol::{
    AgentEvent, ApprovalOption, ApprovalResponse, HarnessName, Update,
  },
  mikage_provider_acp::Harness,
  mikage_server::{Daemon, Server, Token},
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    env,
    io::{self, Write},
    net::SocketAddr,
    process::ExitCode,
  },
  tokio::io::{AsyncBufReadExt, BufReader},
};

mod arguments;
mod error;
mod subcommand;

type Result<T = (), E = Error> = std::result::Result<T, E>;

pub fn run() -> ExitCode {
  if let Err(error) = Arguments::parse().run() {
    eprintln!("error: {error}");

    let mut source = std::error::Error::source(&error);

    while let Some(error) = source {
      eprintln!("       └─ {error}");
      source = error.source();
    }

    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}

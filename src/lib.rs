use {
  self::{
    arguments::Arguments, error::Error, remote::Remote, subcommand::Subcommand,
  },
  camino::{Utf8Path, Utf8PathBuf},
  clap::Parser,
  mikage_client::{Client, Notification},
  mikage_orchestration::Orchestrator,
  mikage_protocol::{
    AgentEvent, ApprovalOption, ApprovalResponse, Event, HarnessName, Item,
    Run, RunId, RunState, ServerMessage, SessionId, SessionState, State,
    StateError, Tail, Thread, ThreadId, ThreadState, Update,
  },
  mikage_provider_acp::Acp,
  mikage_server::{Server, Token},
  serde::Serialize,
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    env,
    io::{self, Write},
    net::SocketAddr,
    process::ExitCode,
  },
  tokio::{
    io::{AsyncBufReadExt, BufReader},
    sync::mpsc,
  },
};

mod arguments;
mod error;
mod remote;
mod subcommand;

type Result<T = (), E = Error> = std::result::Result<T, E>;

const ADDRESS: &str = "127.0.0.1:7271";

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

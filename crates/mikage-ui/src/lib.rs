use {
  self::{
    backend::Backend, connection::Connection, error::Error, message::Message,
    selection::Selection, state::State,
  },
  camino::{Utf8Path, Utf8PathBuf},
  mikage_client::{Client, Notification},
  mikage_protocol::{
    ApprovalId, ApprovalOption, ApprovalOptionKind, ApprovalResponse, Event,
    HarnessName, Item, ProjectId, RunId, RunState, SessionId, SessionState,
    StopReason, ThreadId, ToolCallStatus, Transcript,
  },
  mikage_provider_acp::Harness,
  mikage_server::{Daemon, Server, Token},
  rune::{
    AppSpec, Color, Cx, El, ScrollSpec, Shape, TextEdit, Tx, Waker, canvas,
    col, el, row, text, text_input,
    tok::{self, Theme, type_},
  },
  snafu::{OptionExt, ResultExt, Snafu},
  std::{
    backtrace::Backtrace,
    collections::HashMap,
    env, io,
    net::{AddrParseError, SocketAddr},
    sync::mpsc,
  },
  tokio::runtime::Handle,
};

mod backend;
mod connection;
mod error;
mod logo;
mod message;
mod scene;
mod selection;
mod state;
mod view;

type Result<T = (), E = Error> = std::result::Result<T, E>;

const ADDRESS: &str = "127.0.0.1:7271";

const HARNESS: &str = "claude-code";

const ICON: &[u8] = include_bytes!("../assets/icon.png");

pub fn run() {
  if let Err(error) = rune::set_app_icon(ICON) {
    eprintln!("failed to set app icon: {error}");
  }

  rune::run(AppSpec::<State> {
    scenes: &[("demo", scene::demo)],
    setup: Some(State::setup),
    poll: Some(State::poll),
    min_size: Some((640.0, 400.0)),
    ..AppSpec::new("mikage", (1100.0, 720.0), State::new, view::view)
  });
}

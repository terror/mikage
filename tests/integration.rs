use {
  camino::{Utf8Path, Utf8PathBuf},
  cli::Cli,
  desktop::Desktop,
  indoc::{formatdoc, indoc},
  mikage_client::Client,
  mikage_orchestration::{Checkout, Fixture, Timing},
  mikage_protocol::{
    Exposure, Item, Notification, RunId, RunState, SessionId, State,
    StopReason, ThreadId, WorktreeState,
  },
  mikage_provider::Harness,
  mikage_provider_acp::Acp,
  process::Process,
  serde_json::{Value, json},
  server::Server,
  std::{
    ffi::OsStr,
    fmt::{self, Display, Formatter},
    fs::{self, File},
    io::{self, Read, Write},
    mem,
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::{Duration, SystemTime},
  },
  stream::Stream,
  tempfile::TempDir,
  tokio::{
    runtime::{Builder, Runtime},
    sync::watch,
  },
  tree::Tree,
  turn::Turn,
  ui_script::UiScript,
  watcher::Watcher,
};

mod approval;
mod automation;
mod cli;
mod config;
mod desktop;
mod process;
mod restart;
mod run;
mod server;
mod stream;
mod thread;
mod tree;
mod turn;
mod ui;
mod ui_script;
mod usage;
mod watcher;

fn scrub(mut value: Value, keys: &[&str]) -> Value {
  match &mut value {
    Value::Array(values) => {
      for value in values {
        *value = scrub(value.take(), keys);
      }
    }
    Value::Object(object) => {
      for (key, value) in object {
        if keys.contains(&key.as_str()) {
          assert!(value.is_number(), "{key}: {value}");
          *value = Value::Null;
        } else {
          *value = scrub(value.take(), keys);
        }
      }
    }
    _ => {}
  }

  value
}

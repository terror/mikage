use {
  self::{
    agent::Agent, answered::Answered, error::Error, extra::Extra,
    model_usage::ModelUsage, on_cancel::OnCancel, raw_message::RawMessage,
    raw_notice::RawNotice, raw_task::RawTask, scenario::Scenario,
    settings::Settings, text::Text, text_reply::TextReply,
    token_usage::TokenUsage, wake::Wake,
  },
  super::{Acp, Envelope, Writer},
  agent_client_protocol_schema::{
    IntoOption, MethodDispatchError, ProtocolVersion,
    v1::{self, *},
  },
  camino::{Utf8Path, Utf8PathBuf},
  mikage_protocol::{ErrorChain, RunId},
  mikage_provider::{BoxError, BoxFuture, Process, Spawner, Stderr},
  serde::{Deserialize, Serialize},
  serde_json::{Value, json},
  snafu::{OptionExt, ResultExt, Snafu, ensure},
  std::{
    collections::BTreeSet,
    ffi::OsStr,
    fs::{self, File},
    future,
    io::{self, Write},
    str::FromStr,
  },
  tokio::{
    io::{
      AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt,
      BufReader,
    },
    process::Command,
  },
};

mod agent;
mod answered;
mod error;
mod extra;
mod model_usage;
mod on_cancel;
mod raw_message;
mod raw_notice;
mod raw_task;
mod scenario;
mod settings;
mod text;
mod text_reply;
mod token_usage;
mod update;
mod wake;

type Result<T = (), E = Error> = std::result::Result<T, E>;

pub type Tools =
  fn(McpServerHttp, String) -> BoxFuture<'static, Result<String, BoxError>>;

pub struct Fake {
  pub args: Vec<String>,
  pub env: Vec<(String, String)>,
  pub tools: Tools,
}

impl Fake {
  pub const PROGRAM: &str = "fake-agent";

  #[must_use]
  pub fn acp() -> Acp {
    Acp {
      spawner: Spawner::new(Self::spawn),
    }
  }

  pub async fn run(
    self,
    stdin: impl AsyncRead + Send + Unpin,
    stdout: impl AsyncWrite + Send + Unpin + 'static,
    mut stderr: impl AsyncWrite + Send + Unpin,
  ) -> i32 {
    let Err(error) = self.start(stdin, stdout, &mut stderr).await else {
      return 0;
    };

    let message = format!("{}\n", ErrorChain(&error));

    stderr.write_all(message.as_bytes()).await.ok();

    stderr.flush().await.ok();

    1
  }

  fn spawn(command: &mut Command, stderr: Stderr) -> io::Result<Process> {
    let std = command.as_std();

    if std.get_program() != Self::PROGRAM {
      return Process::spawn(command, stderr);
    }

    let text = |text: &OsStr| text.to_str().unwrap().to_owned();

    let fake = Self {
      args: std.get_args().map(text).collect(),
      env: std
        .get_envs()
        .filter_map(|(key, value)| Some((text(key), text(value?))))
        .collect(),
      tools: |_, _| {
        Box::pin(async { Err("only the program can call tools".into()) })
      },
    };

    Ok(Process::memory(stderr, |stdin, stdout, stderr| {
      fake.run(stdin, stdout, stderr)
    }))
  }

  async fn start(
    self,
    stdin: impl AsyncRead + Send + Unpin,
    stdout: impl AsyncWrite + Send + Unpin + 'static,
    stderr: &mut (impl AsyncWrite + Send + Unpin),
  ) -> Result {
    let settings = Settings::new(self.env)?;

    match self.args.first().map(String::as_str) {
      None => {
        Agent::new(settings, stdout, self.tools)
          .run(stdin, stderr)
          .await
      }
      Some("login") => settings.sign_in(),
      Some("text") => Text(&self.args).run(stdin, stdout).await,
      Some(argument) => error::UnknownArgument { argument }.fail(),
    }
  }
}

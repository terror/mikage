use {
  self::{
    agent::Agent, call_args::CallArgs, call_result::CallResult,
    compacted::Compacted, cost::Cost, data::Data, delta::Delta, entry::Entry,
    envelope::Envelope, error::Error, message::Message, model::Model,
    record::Record, request::Request, scenario::Scenario, steering::Steering,
    text::Text, token_usage::TokenUsage,
  },
  super::Pi,
  mikage_protocol::ErrorChain,
  mikage_provider::{Process, Spawner, Stderr},
  serde::{Deserialize, Serialize},
  snafu::Snafu,
  std::{io, mem, str::FromStr},
  tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader},
    process::Command,
  },
};

mod agent;
mod call_args;
mod call_result;
mod compacted;
mod cost;
mod data;
mod delta;
mod entry;
mod envelope;
mod error;
mod message;
mod model;
mod record;
mod request;
mod scenario;
mod steering;
mod text;
mod token_usage;

type Result<T = (), E = Error> = std::result::Result<T, E>;

pub struct Fake {
  args: Vec<String>,
  env: Vec<(String, String)>,
}

impl Fake {
  pub const MODEL: &str = "FAKE_PI_MODEL";

  pub const PROGRAM: &str = "fake-pi";

  #[must_use]
  pub fn pi() -> Pi {
    Pi::new(Spawner::new(Self::spawn))
  }

  async fn run(
    self,
    stdin: impl AsyncRead + Unpin,
    stdout: impl AsyncWrite + Unpin,
    mut stderr: impl AsyncWrite + Unpin,
  ) -> i32 {
    let Err(error) = self.start(stdin, stdout).await else {
      return 0;
    };

    let message = format!("{}\n", ErrorChain(&error));

    stderr.write_all(message.as_bytes()).await.ok();

    stderr.flush().await.ok();

    1
  }

  fn spawn(command: &mut Command, stderr: Stderr) -> io::Result<Process> {
    Process::fake(
      command,
      stderr,
      Self::PROGRAM,
      |args, env, stdin, stdout, stderr| {
        Self { args, env }.run(stdin, stdout, stderr)
      },
    )
  }

  async fn start(
    self,
    stdin: impl AsyncRead + Unpin,
    mut stdout: impl AsyncWrite + Unpin,
  ) -> Result {
    let model = self
      .env
      .into_iter()
      .find(|(key, _)| key == Self::MODEL)
      .map_or_else(|| "foo".into(), |(_, model)| model);

    let mut agent = Agent::new(model);

    let mut args = self.args.into_iter();

    while let Some(argument) = args.next() {
      match argument.as_str() {
        "--extension" => {
          args.next();
        }
        "--no-extensions" | "--no-session" | "--no-tools" | "--offline" => {}
        "--session-id" => agent.resume(args.next()),
        "--version" => return Ok(stdout.write_all(b"1.2.3\n").await?),
        _ => return error::UnknownArgument { argument }.fail(),
      }
    }

    let mut lines = BufReader::new(stdin).lines();

    while let Some(line) = lines.next_line().await? {
      for record in agent.receive(serde_json::from_str(&line)?)? {
        let mut line = serde_json::to_vec(&record)?;

        line.push(b'\n');

        stdout.write_all(&line).await?;
      }

      stdout.flush().await?;
    }

    Ok(())
  }
}

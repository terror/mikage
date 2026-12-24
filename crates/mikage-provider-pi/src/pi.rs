use super::*;

#[derive(Default)]
pub struct Pi {
  spawner: Spawner,
}

impl Pi {
  const EXTENSION: &'static str = include_str!("extension.ts");

  pub(crate) const GATE: &'static str = "mikage-tool";

  pub(crate) const MODE: &'static str = "mode";

  pub(crate) const MODEL: &'static str = "model";

  const PROBE_TIMEOUT: Duration = Duration::from_mins(1);

  const TEXT: [&'static str; 4] =
    ["--no-session", "--offline", "--no-extensions", "--no-tools"];

  const THINKING: &'static str = "thinking";

  async fn catalog(rpc: &Rpc) -> Result<Option<Vec<ConfigOption>>> {
    let state = rpc.request(GetState).await?;

    if state.model.is_none() {
      return Ok(None);
    }

    Ok(Some(Self::options(rpc, PiMode::default()).await?))
  }

  fn config_value(value: String) -> ConfigValue {
    let mut characters = value.chars();

    let name = characters
      .next()
      .map(|first| first.to_ascii_uppercase())
      .into_iter()
      .chain(characters)
      .collect();

    ConfigValue { name, value }
  }

  fn configuration(
    state: &State,
    models: &[Model],
    levels: Vec<String>,
    mode: PiMode,
  ) -> Vec<ConfigOption> {
    let model = state.model.as_ref().map(|model| ConfigOption {
      category: Some(Category::Model),
      current: model.value(),
      id: Self::MODEL.into(),
      name: "Model".into(),
      values: models
        .iter()
        .map(|model| ConfigValue {
          name: model.name.clone(),
          value: model.value(),
        })
        .collect(),
    });

    let thinking = ConfigOption {
      category: Some(Category::ThoughtLevel),
      current: state.thinking_level.clone(),
      id: Self::THINKING.into(),
      name: "Thinking".into(),
      values: levels.into_iter().map(Self::config_value).collect(),
    };

    let mode = ConfigOption {
      category: Some(Category::Mode),
      current: mode.to_string(),
      id: Self::MODE.into(),
      name: "Mode".into(),
      values: PiMode::iter()
        .map(|mode| Self::config_value(mode.to_string()))
        .collect(),
    };

    model.into_iter().chain([thinking, mode]).collect()
  }

  pub fn new(spawner: Spawner) -> Self {
    Self { spawner }
  }

  pub(crate) async fn options(
    rpc: &Rpc,
    mode: PiMode,
  ) -> Result<Vec<ConfigOption>> {
    let state = rpc.request(GetState).await?;

    let models = rpc.request(GetAvailableModels).await?;

    let levels = rpc.request(GetAvailableThinkingLevels).await?;

    Ok(Self::configuration(
      &state,
      &models.models,
      levels.levels,
      mode,
    ))
  }

  async fn ready(&self, harness: Harness) -> Probe {
    let version = tokio::time::timeout(Self::PROBE_TIMEOUT, async {
      self
        .spawner
        .spawn(
          Command::new(&harness.program)
            .args(&harness.args)
            .arg("--version")
            .envs(&harness.env),
          Stderr::Null,
        )?
        .output(&[])
        .await
    })
    .await
    .ok()
    .and_then(io::Result::ok)
    .filter(|output| output.status.success())
    .and_then(|output| String::from_utf8(output.stdout).ok())
    .map(|version| version.trim().to_owned())
    .filter(|version| !version.is_empty());

    let state = tokio::time::timeout(Self::PROBE_TIMEOUT, async {
      let (rpc, _records) = Rpc::spawn(Spawn {
        args: Vec::new(),
        cwd: &std::env::temp_dir(),
        env: BTreeMap::new(),
        harness: &harness,
        spawner: &self.spawner,
        stderr: Stderr::Null,
      })?;

      let options = Self::catalog(&rpc).await;

      rpc.kill().await;

      options
    })
    .await;

    let probe = Probe {
      version,
      ..Probe::new(ProbeStatus::Ready)
    };

    match state {
      Ok(Ok(Some(options))) => Probe { options, ..probe },
      Ok(Ok(None)) => Probe {
        auth: vec![AuthMethod {
          description: Some("Run `pi` and sign in with /login".into()),
          id: "login".into(),
          kind: AuthKind::Terminal {
            command: command_line([], harness.argv()),
          },
          name: "Log in".into(),
        }],
        status: ProbeStatus::Unauthenticated,
        ..probe
      },
      Ok(Err(error)) => Probe {
        message: Some(ErrorChain(&error).to_string()),
        status: if error.missing() {
          ProbeStatus::Missing
        } else if probe.version.is_some() {
          ProbeStatus::Warning
        } else {
          ProbeStatus::Error
        },
        ..probe
      },
      Err(_) => Probe {
        message: Some(
          mikage_provider::error::StartTimeout {
            harness: harness.name,
            timeout: Self::PROBE_TIMEOUT,
          }
          .build()
          .to_string(),
        ),
        status: ProbeStatus::Error,
        ..probe
      },
    }
  }

  async fn reply(
    rpc: &Rpc,
    records: &mut mpsc::UnboundedReceiver<Record>,
    model: Option<String>,
    prompt: String,
  ) -> Result<String> {
    if let Some(model) = model {
      rpc.request(model.parse::<SetModel>()?).await?;
    }

    rpc.request(Prompt::new(prompt, Vec::new())).await?;

    let mut failure = None;

    loop {
      match records.recv().await.context(error::ConnectionClosed {
        command: Prompt::NAME,
      })? {
        Record::AgentSettled { .. } => break,
        Record::MessageEnd {
          message:
            Message {
              error,
              role: Role::Assistant,
              stop_reason,
              ..
            },
        } => {
          failure = (stop_reason == Some(PiStopReason::Error))
            .then(|| error.unwrap_or_default());
        }
        _ => {}
      }
    }

    if let Some(message) = failure {
      return error::ModelFailed { message }.fail();
    }

    Ok(
      rpc
        .request(GetLastAssistantText)
        .await?
        .text
        .unwrap_or_default()
        .trim()
        .into(),
    )
  }

  async fn start(&self, request: OpenSession) -> Result<Opened> {
    let extension = request.log.with_extension("ts");

    std::fs::write(&extension, Self::EXTENSION).context(
      error::ExtensionWrite {
        path: extension.clone(),
      },
    )?;

    let log = File::create(&request.log).context(error::LogCreate {
      path: request.log.clone(),
    })?;

    let handoff = Handoff::new(request.mcp.as_ref(), &request.servers)?;

    let args = ["--extension".into(), extension.to_string()]
      .into_iter()
      .chain(
        request
          .resume
          .iter()
          .flat_map(|resume| ["--session-id".into(), resume.native.clone()]),
      )
      .collect::<Vec<String>>();

    let (rpc, records) = Rpc::spawn(Spawn {
      args,
      cwd: request.cwd.as_std_path(),
      env: handoff.env(),
      harness: &request.harness,
      spawner: &self.spawner,
      stderr: Stderr::File(log),
    })?;

    let state = rpc.request(GetState).await?;

    ensure!(state.model.is_some(), error::NoModel);

    let resumed = request.resume.is_some() && state.message_count > 0;

    let mode = PiMode::default();

    let options = Self::options(&rpc, mode).await?;

    let (turns, events) = Turns::new();

    let commands = rpc
      .request(GetCommands)
      .await?
      .commands
      .into_iter()
      .map(|command| SlashCommand {
        description: command.description.unwrap_or_default(),
        hint: None,
        name: command.name,
      })
      .collect();

    turns.commands(commands);

    Ok(Opened {
      events,
      native: state.session_id,
      options,
      session: Box::new(PiSession::spawn(
        Arc::new(rpc),
        records,
        turns,
        request.history.filter(|_| !resumed),
        mode,
      )),
    })
  }

  async fn write(
    &self,
    harness: &Harness,
    Generation { model, prompt, .. }: Generation,
  ) -> Result<String> {
    let dir = TempDir::new().context(error::TempDir)?;

    let (rpc, mut records) = Rpc::spawn(Spawn {
      args: Self::TEXT.map(Into::into).into(),
      cwd: dir.path(),
      env: BTreeMap::new(),
      harness,
      spawner: &self.spawner,
      stderr: Stderr::Null,
    })?;

    let reply = Self::reply(
      &rpc,
      &mut records,
      model.or_else(|| harness.text.as_ref()?.model.clone()),
      prompt,
    )
    .await;

    rpc.kill().await;

    reply
  }
}

impl Driver for Pi {
  fn open(
    &self,
    request: OpenSession,
  ) -> BoxFuture<'_, mikage_provider::Result<Opened>> {
    Box::pin(async move {
      let harness = request.harness.name.clone();

      match self.start(request).await {
        Err(Error::NoModel { .. }) => {
          mikage_provider::error::Unauthenticated { harness }.fail()
        }
        result => result
          .boxed()
          .context(mikage_provider::error::Open { harness }),
      }
    })
  }

  fn probe(&self, harness: &Harness) -> BoxFuture<'_, Probe> {
    Box::pin(self.ready(harness.clone()))
  }

  fn sign_in(
    &self,
    harness: Harness,
    _method: String,
  ) -> BoxFuture<'_, mikage_provider::Result> {
    Box::pin(async move {
      mikage_provider::error::SignInUnsupported {
        harness: harness.name,
      }
      .fail()
    })
  }

  fn text(
    &self,
    harness: &Harness,
    request: Generation,
  ) -> BoxFuture<'_, Result<String, BoxError>> {
    let harness = harness.clone();

    Box::pin(async move { self.write(&harness, request).await.boxed() })
  }
}

#[cfg(test)]
mod tests {
  use {
    super::{fake::Fake, *},
    mikage_protocol::Exposure,
    mikage_provider::{
      DriverKind, Exchange, Instructions, ProviderEvent, Versions,
    },
    std::{ffi::OsStr, path::PathBuf},
    tempfile::TempDir,
  };

  fn fake(model: &str) -> Harness {
    Harness {
      args: Vec::new(),
      driver: DriverKind::Pi,
      enabled: true,
      env: [(Fake::MODEL.into(), model.into())].into(),
      exposure: Exposure::Direct,
      instructions: Instructions::Prompt,
      label: "foo".into(),
      name: "foo".parse().unwrap(),
      program: Fake::PROGRAM.into(),
      text: None,
      versions: Versions::default(),
    }
  }

  fn open(dir: &TempDir, model: &str) -> OpenSession {
    OpenSession {
      cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
      harness: fake(model),
      history: None,
      log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
      mcp: None,
      resume: None,
      servers: Vec::new(),
    }
  }

  #[tokio::test]
  async fn commands() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange
      .expect([ProviderEvent::Commands {
        commands: vec![
          SlashCommand {
            description: "bar".into(),
            hint: None,
            name: "foo".into(),
          },
          SlashCommand {
            description: String::new(),
            hint: None,
            name: "baz".into(),
          },
        ],
      }])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn compaction() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let run = exchange.prompt("compact");

    exchange
      .expect([
        ProviderEvent::ItemDelta {
          event: AgentEvent::Compaction {
            id: "1".into(),
            state: CompactionState::Running,
          },
          run,
        },
        ProviderEvent::ItemDelta {
          event: AgentEvent::Compaction {
            id: "1".into(),
            state: CompactionState::Completed {
              reduction: Some(Reduction {
                after: 8_000,
                before: 53_000,
              }),
            },
          },
          run,
        },
        Exchange::says(run, "bar"),
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn conformance() {
    let commands = &["foo", "baz"];

    mikage_provider::conformance(
      &Fake::pi(),
      fake("foo"),
      commands,
      commands,
      "pi rejected `prompt`: unknown scenario `qux`",
    )
    .await;
  }

  #[test]
  fn config_value() {
    #[track_caller]
    fn case(value: &str, name: &str) {
      assert_eq!(
        Pi::config_value(value.into()),
        ConfigValue {
          name: name.into(),
          value: value.into(),
        },
      );
    }

    case("", "");
    case("foo", "Foo");
    case("éa", "éa");
  }

  #[tokio::test]
  async fn generate() {
    async fn case(
      model: Option<&str>,
      prompt: &str,
      expected: Result<&str, &str>,
    ) {
      assert_eq!(
        Fake::pi()
          .generate(
            &fake("foo"),
            Generation {
              model: model.map(Into::into),
              prompt: prompt.into(),
              timeout: Duration::from_mins(1),
            },
          )
          .await
          .map_err(|error| ErrorChain(&error).to_string()),
        expected.map(str::to_owned).map_err(str::to_owned),
      );
    }

    case(Some("bar/baz"), "model", Ok("baz")).await;

    case(None, "model", Ok("foo")).await;

    case(
      None,
      "error",
      Err("failed to generate text with `foo`: model failed: bar"),
    )
    .await;

    case(None, "retry", Ok("bar")).await;

    case(
      Some("baz"),
      "model",
      Err(
        "failed to generate text with `foo`: pi models are named `provider/model`, not `baz`",
      ),
    )
    .await;
  }

  #[tokio::test]
  async fn damaged_response() {
    let harness = Harness {
      args: vec![
        "-c".into(),
        r#"read line; echo '{"type":"response","id":"0"}'"#.into(),
      ],
      program: "sh".into(),
      ..fake("foo")
    };

    let (rpc, _records) = Rpc::spawn(Spawn {
      args: Vec::new(),
      cwd: &std::env::temp_dir(),
      env: BTreeMap::new(),
      harness: &harness,
      spawner: &Spawner::default(),
      stderr: Stderr::Null,
    })
    .unwrap();

    assert_eq!(
      ErrorChain(&rpc.request(Abort).await.unwrap_err()).to_string(),
      "failed to deserialize `abort` response: missing field `success`",
    );
  }

  #[tokio::test]
  async fn handoff() {
    #[track_caller]
    fn mode(path: &Path) -> u32 {
      path.metadata().unwrap().permissions().mode() & 0o777
    }

    async fn case(model: &'static str, authenticated: bool) {
      let dir = TempDir::new().unwrap();

      let (sender, receiver) = std::sync::mpsc::channel();

      let pi = Pi::new(Spawner::new(move |command, stderr| {
        let env = command
          .as_std()
          .get_envs()
          .map(|(name, value)| (name.to_str().unwrap(), value.unwrap()))
          .collect::<BTreeMap<&str, &OsStr>>();

        assert_eq!(
          env.keys().copied().collect::<Vec<&str>>(),
          [Fake::MODEL, "MIKAGE_HANDOFF"],
        );

        let path = PathBuf::from(env["MIKAGE_HANDOFF"]);

        assert_eq!(mode(&path), 0o600);

        assert_eq!(mode(path.parent().unwrap()), 0o700);

        assert_eq!(
          serde_json::from_slice::<Value>(&std::fs::read(&path).unwrap())
            .unwrap(),
          serde_json::json!({
            "instructions": "foo",
            "servers": {
              "bob": {"headers": {"Bar": "baz"}, "url": "https://qux"},
              "foo": {
                "args": ["bar"],
                "command": "baz",
                "env": {"QUX": "quux"},
              },
            },
            "token": "bar",
            "url": "baz",
          }),
        );

        sender.send(path).unwrap();

        Fake::pi().spawner.spawn(command, stderr)
      }));

      let opened = pi
        .open(OpenSession {
          mcp: Some(Mcp {
            bridge: "/qux".into(),
            instructions: "foo".into(),
            token: "bar".into(),
            url: "baz".into(),
          }),
          servers: vec![
            McpServer::Stdio {
              args: vec!["bar".into()],
              command: "baz".into(),
              env: [("QUX".into(), "quux".into())].into(),
              name: "foo".parse().unwrap(),
            },
            McpServer::Http {
              headers: [("Bar".into(), "baz".into())].into(),
              name: "bob".parse().unwrap(),
              url: "https://qux".into(),
            },
          ],
          ..open(&dir, model)
        })
        .await;

      assert_eq!(opened.is_ok(), authenticated);

      assert!(!receiver.recv().unwrap().parent().unwrap().exists());
    }

    case("foo", true).await;
    case("", false).await;
  }

  #[tokio::test]
  async fn mode() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let run = exchange.prompt("write");

    exchange
      .expect([
        Exchange::says(run, "bar"),
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange
      .session
      .configure(Pi::MODE.into(), "manual".into())
      .await
      .unwrap();

    let run = exchange.prompt("/mikage-mode full-access");

    exchange
      .expect([Exchange::ended(
        run,
        TurnOutcome::Failed {
          message: "pi rejected `prompt`: unknown scenario `/mikage-mode \
                    full-access`"
            .into(),
        },
      )])
      .await;

    let run = exchange.prompt("write");

    let (request, ask) = exchange.asks(run).await;

    assert_eq!(ask.title, "baz");

    exchange
      .session
      .respond(
        request,
        ApprovalResponse::Selected {
          option: "allow".into(),
        },
      )
      .await
      .unwrap();

    exchange
      .expect([
        Exchange::says(run, "bar"),
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn open_unauthenticated() {
    let dir = TempDir::new().unwrap();

    assert_eq!(
      Fake::pi()
        .open(open(&dir, ""))
        .await
        .err()
        .unwrap()
        .to_string(),
      "`foo` is not signed in",
    );
  }

  #[tokio::test]
  async fn probe() {
    fn option(
      category: Category,
      current: &str,
      id: &str,
      name: &str,
      values: &[(&str, &str)],
    ) -> ConfigOption {
      ConfigOption {
        category: Some(category),
        current: current.into(),
        id: id.into(),
        name: name.into(),
        values: values
          .iter()
          .map(|(name, value)| ConfigValue {
            name: (*name).into(),
            value: (*value).into(),
          })
          .collect(),
      }
    }

    assert_eq!(
      Fake::pi().probe(&fake("foo")).await,
      Probe {
        account: None,
        auth: Vec::new(),
        message: None,
        options: vec![
          option(
            Category::Model,
            "bar/foo",
            "model",
            "Model",
            &[("Foo", "bar/foo"), ("Baz", "bar/baz")]
          ),
          option(
            Category::ThoughtLevel,
            "off",
            "thinking",
            "Thinking",
            &[("Off", "off")]
          ),
          option(
            Category::Mode,
            "full-access",
            "mode",
            "Mode",
            &[("Full-access", "full-access"), ("Manual", "manual")]
          ),
        ],
        status: ProbeStatus::Ready,
        support: None,
        version: Some("1.2.3".into()),
      },
    );

    assert_eq!(
      Fake::pi().probe(&fake("")).await,
      Probe {
        account: None,
        auth: vec![AuthMethod {
          description: Some("Run `pi` and sign in with /login".into()),
          id: "login".into(),
          kind: AuthKind::Terminal {
            command: command_line([], [Fake::PROGRAM]),
          },
          name: "Log in".into(),
        }],
        message: None,
        options: Vec::new(),
        status: ProbeStatus::Unauthenticated,
        support: None,
        version: Some("1.2.3".into()),
      },
    );

    assert_eq!(
      Fake::pi()
        .probe(&Harness {
          args: vec!["-c".into(), "read -r _".into()],
          program: "sh".into(),
          ..fake("foo")
        })
        .await,
      Probe {
        account: None,
        auth: Vec::new(),
        message: Some("connection closed before `get_state` response".into()),
        options: Vec::new(),
        status: ProbeStatus::Error,
        support: None,
        version: None,
      },
    );

    assert_eq!(
      Fake::pi()
        .probe(&Harness {
          program: "/foo".into(),
          ..fake("foo")
        })
        .await,
      Probe {
        account: None,
        auth: Vec::new(),
        message: Some(
          "failed to spawn pi `/foo`: No such file or directory (os error 2)"
            .into()
        ),
        options: Vec::new(),
        status: ProbeStatus::Missing,
        support: None,
        version: None,
      },
    );
  }

  #[tokio::test]
  async fn steer_command() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let run = exchange.prompt("/foo");

    exchange
      .session
      .configure(Pi::MODEL.into(), "bar/baz".into())
      .await
      .unwrap();

    let next = RunId::generate();

    exchange
      .session
      .steer(run, TurnInput::new(next, "foo"))
      .unwrap();

    exchange
      .expect([Exchange::ended(run, TurnOutcome::ended())])
      .await;

    exchange
      .session
      .start_turn(TurnInput::new(next, "foo"))
      .unwrap();

    exchange
      .expect([
        Exchange::says(next, "bar"),
        Exchange::ended(next, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn steer_cancelled() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let run = exchange.prompt("wait");

    exchange.expect([Exchange::says(run, "wait")]).await;

    exchange
      .session
      .steer(run, TurnInput::new(RunId::generate(), "hold"))
      .unwrap();

    let cancelled = RunId::generate();

    exchange
      .session
      .steer(run, TurnInput::new(cancelled, "foo"))
      .unwrap();

    exchange.session.interrupt(cancelled).unwrap();

    exchange
      .session
      .configure(Pi::MODEL.into(), "bar/baz".into())
      .await
      .unwrap();

    exchange.session.interrupt(run).unwrap();

    exchange
      .expect([Exchange::ended(run, TurnOutcome::cancelled())])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn steer_asks() {
    async fn steer(exchange: &mut Exchange) -> (RunId, RunId, ApprovalId) {
      let run = exchange.prompt("wait");

      exchange.expect([Exchange::says(run, "wait")]).await;

      let next = RunId::generate();

      exchange
        .session
        .steer(run, TurnInput::new(next, "ask"))
        .unwrap();

      let (request, _) = exchange.asks(run).await;

      (run, next, request)
    }

    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let (run, next, request) = steer(&mut exchange).await;

    exchange
      .session
      .respond(
        request,
        ApprovalResponse::Selected {
          option: "allow".into(),
        },
      )
      .await
      .unwrap();

    exchange
      .expect([
        ProviderEvent::TurnSteered {
          next,
          outcome: TurnOutcome::ended(),
          run,
        },
        Exchange::says(next, "bar"),
        Exchange::ended(next, TurnOutcome::ended()),
      ])
      .await;

    let (run, _, _) = steer(&mut exchange).await;

    exchange
      .close([Exchange::ended(run, TurnOutcome::session_ended())])
      .await;
  }

  #[tokio::test]
  async fn retry() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let retry = |run, attempt, reason: &str, state| ProviderEvent::ItemDelta {
      event: AgentEvent::Retry(Retry {
        attempt,
        limit: Some(3),
        reason: reason.into(),
        state,
      }),
      run,
    };

    let retrying = RetryState::Retrying { wait: Some(2000) };

    let run = exchange.prompt("retry");

    exchange
      .expect([
        retry(run, 1, "foo", retrying),
        retry(run, 1, "foo", RetryState::Recovered),
        Exchange::says(run, "bar"),
        retry(run, 1, "foo", retrying),
        retry(run, 1, "foo", RetryState::Recovered),
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    let run = exchange.prompt("exhaust");

    exchange
      .expect([
        retry(run, 1, "foo", retrying),
        retry(run, 2, "foo", retrying),
        retry(run, 2, "bar", RetryState::Failed),
        Exchange::ended(
          run,
          TurnOutcome::Failed {
            message: "bar".into(),
          },
        ),
      ])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn stop_reason() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    for (text, outcome) in [
      (
        "error",
        TurnOutcome::Failed {
          message: "bar".into(),
        },
      ),
      (
        "length",
        TurnOutcome::Completed {
          stop_reason: StopReason::MaxTokens,
        },
      ),
    ] {
      let run = exchange.prompt(text);

      exchange.expect([Exchange::ended(run, outcome)]).await;
    }

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn tool() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let run = exchange.prompt("tool");

    exchange
      .expect([
        ProviderEvent::ItemDelta {
          event: AgentEvent::ToolCall {
            detail: ToolDetail {
              content: Vec::new(),
              input: Some(r#"{"path":"foo"}"#.into()),
              kind: ToolKind::Read,
              locations: vec!["foo".into()],
            },
            id: "foo".into(),
            status: ToolCallStatus::InProgress,
            title: "read foo".into(),
          },
          run,
        },
        ProviderEvent::ItemDelta {
          event: AgentEvent::ToolCallUpdate {
            detail: ToolDetail {
              content: vec![ToolContent::Text { text: "bar".into() }],
              ..ToolDetail::default()
            },
            id: "foo".into(),
            status: Some(ToolCallStatus::Completed),
            title: None,
          },
          run,
        },
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn unprompted() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let run = exchange.prompt("wake");

    exchange
      .expect([
        Exchange::says(run, "bar"),
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    let run = exchange.wakes(None).await;

    exchange
      .expect([
        Exchange::says(run, "woken"),
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn usage() {
    let mut exchange = Exchange::open(&Fake::pi(), fake("foo")).await;

    exchange.commands(&["foo", "baz"]).await;

    let run = exchange.prompt("usage");

    exchange
      .expect([
        Exchange::says(run, "bar"),
        ProviderEvent::Used {
          run,
          usage: Usage {
            context: None,
            cost: Some(Cost {
              amount: 0.5,
              currency: "USD".into(),
            }),
            model: Some("foo".into()),
            tokens: Tokens {
              cache_read: 8,
              cache_write: 16,
              input: 2,
              output: 4,
              reasoning: 1,
            },
          },
        },
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
  }
}

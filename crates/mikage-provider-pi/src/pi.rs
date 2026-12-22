use super::*;

#[derive(Default)]
pub struct Pi;

impl Pi {
  const EXTENSION: &'static str = include_str!("extension.ts");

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
    let version = tokio::time::timeout(
      Self::PROBE_TIMEOUT,
      Command::new(&harness.program)
        .args(&harness.args)
        .arg("--version")
        .envs(&harness.env)
        .output_shared(),
    )
    .await
    .ok()
    .and_then(Result::ok)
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
        stderr: Stdio::null(),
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
      env: request
        .mcp
        .as_ref()
        .map_or_default(mikage_provider::Mcp::env),
      harness: &request.harness,
      stderr: log.into(),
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
      stderr: Stdio::null(),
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
    super::*,
    mikage_protocol::Exposure,
    mikage_provider::{DriverKind, Instructions, ProviderEvent, Versions},
    tempfile::TempDir,
  };

  const SCRIPT: &str = include_str!("../../../tests/fake-pi.sh");

  fn fake(model: &str) -> Harness {
    Harness {
      args: vec!["-c".into(), SCRIPT.into(), "pi".into()],
      driver: DriverKind::Pi,
      enabled: true,
      env: [("MODEL".into(), model.into())].into(),
      exposure: Exposure::Direct,
      instructions: Instructions::Prompt,
      label: "foo".into(),
      name: "foo".parse().unwrap(),
      program: "sh".into(),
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
    }
  }

  #[tokio::test]
  async fn commands() {
    let dir = TempDir::new().unwrap();

    let mut opened = Pi.open(open(&dir, "foo")).await.unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::Commands {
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
      },
    );
  }

  #[tokio::test]
  async fn conformance() {
    let dir = TempDir::new().unwrap();

    mikage_provider::conformance(&Pi, open(&dir, "foo")).await;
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
        Pi.generate(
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

    case(None, "retry", Ok("")).await;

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
      ..fake("foo")
    };

    let (rpc, _records) = Rpc::spawn(Spawn {
      args: Vec::new(),
      cwd: &std::env::temp_dir(),
      env: BTreeMap::new(),
      harness: &harness,
      stderr: Stdio::null(),
    })
    .unwrap();

    assert_eq!(
      ErrorChain(&rpc.request(Abort).await.unwrap_err()).to_string(),
      "failed to deserialize `abort` response: missing field `success`",
    );
  }

  #[tokio::test]
  async fn open_unauthenticated() {
    let dir = TempDir::new().unwrap();

    assert_eq!(
      Pi.open(open(&dir, "")).await.err().unwrap().to_string(),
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
      Pi.probe(&fake("foo")).await,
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
        version: None,
      },
    );

    assert_eq!(
      Pi.probe(&fake("")).await,
      Probe {
        account: None,
        auth: vec![AuthMethod {
          description: Some("Run `pi` and sign in with /login".into()),
          id: "login".into(),
          kind: AuthKind::Terminal {
            command: command_line([], ["sh", "-c", SCRIPT, "pi"]),
          },
          name: "Log in".into(),
        }],
        message: None,
        options: Vec::new(),
        status: ProbeStatus::Unauthenticated,
        support: None,
        version: None,
      },
    );

    assert_eq!(
      Pi.probe(&Harness {
        args: vec!["-c".into(), "read -r _".into()],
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
      Pi.probe(&Harness {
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
    let dir = TempDir::new().unwrap();

    let mut opened = Pi.open(open(&dir, "foo")).await.unwrap();

    opened.events.recv().await.unwrap();

    let (run, next) = (RunId::generate(), RunId::generate());

    opened
      .session
      .start_turn(TurnInput::new(run, "/foo"))
      .unwrap();

    opened
      .session
      .configure(Pi::MODEL.into(), "bar/baz".into())
      .await
      .unwrap();

    opened
      .session
      .steer(run, TurnInput::new(next, "foo"))
      .unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::ended(),
        run,
      },
    );

    opened
      .session
      .start_turn(TurnInput::new(next, "foo"))
      .unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::ItemDelta {
        event: AgentEvent::MessageChunk { text: "bar".into() },
        run: next,
      },
    );

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::ended(),
        run: next,
      },
    );
  }

  #[tokio::test]
  async fn steer_cancelled() {
    let dir = TempDir::new().unwrap();

    let mut opened = Pi.open(open(&dir, "foo")).await.unwrap();

    opened.events.recv().await.unwrap();

    let (run, held, cancelled) =
      (RunId::generate(), RunId::generate(), RunId::generate());

    opened
      .session
      .start_turn(TurnInput::new(run, "wait"))
      .unwrap();

    opened.events.recv().await.unwrap();

    opened
      .session
      .steer(run, TurnInput::new(held, "hold"))
      .unwrap();

    opened
      .session
      .steer(run, TurnInput::new(cancelled, "foo"))
      .unwrap();

    opened.session.interrupt(cancelled).unwrap();

    opened
      .session
      .configure(Pi::MODEL.into(), "bar/baz".into())
      .await
      .unwrap();

    opened.session.interrupt(run).unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::cancelled(),
        run,
      },
    );
  }

  #[tokio::test]
  async fn steer_asks() {
    async fn steer(opened: &mut Opened, run: RunId, next: RunId) -> ApprovalId {
      opened
        .session
        .start_turn(TurnInput::new(run, "wait"))
        .unwrap();

      opened.events.recv().await.unwrap();

      opened
        .session
        .steer(run, TurnInput::new(next, "ask"))
        .unwrap();

      let ProviderEvent::RequestOpened { request, .. } =
        opened.events.recv().await.unwrap()
      else {
        panic!("expected a request");
      };

      request
    }

    let dir = TempDir::new().unwrap();

    let mut opened = Pi.open(open(&dir, "foo")).await.unwrap();

    opened.events.recv().await.unwrap();

    let (run, next) = (RunId::generate(), RunId::generate());

    let request = steer(&mut opened, run, next).await;

    opened
      .session
      .respond(
        request,
        ApprovalResponse::Selected {
          option: "allow".into(),
        },
      )
      .await
      .unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::TurnSteered {
        next,
        outcome: TurnOutcome::ended(),
        run,
      },
    );

    opened.events.recv().await.unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::ended(),
        run: next,
      },
    );

    let run = RunId::generate();

    steer(&mut opened, run, RunId::generate()).await;

    opened.session.close().await;

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::session_ended(),
        run,
      },
    );
  }

  #[tokio::test]
  async fn stop_reason() {
    async fn case(opened: &mut Opened, text: &str, outcome: TurnOutcome) {
      let run = RunId::generate();

      opened
        .session
        .start_turn(TurnInput::new(run, text))
        .unwrap();

      assert_eq!(
        opened.events.recv().await.unwrap(),
        ProviderEvent::TurnEnded { outcome, run },
      );
    }

    let dir = TempDir::new().unwrap();

    let mut opened = Pi.open(open(&dir, "foo")).await.unwrap();

    opened.events.recv().await.unwrap();

    case(
      &mut opened,
      "error",
      TurnOutcome::Failed {
        message: "bar".into(),
      },
    )
    .await;

    case(
      &mut opened,
      "length",
      TurnOutcome::Completed {
        stop_reason: StopReason::MaxTokens,
      },
    )
    .await;

    case(&mut opened, "retry", TurnOutcome::ended()).await;
  }

  #[tokio::test]
  async fn unprompted() {
    let dir = TempDir::new().unwrap();

    let mut opened = Pi.open(open(&dir, "foo")).await.unwrap();

    opened.events.recv().await.unwrap();

    let run = RunId::generate();

    opened
      .session
      .start_turn(TurnInput::new(run, "wake"))
      .unwrap();

    opened.events.recv().await.unwrap();

    opened.events.recv().await.unwrap();

    let ProviderEvent::TurnStarted { notice: None, run } =
      opened.events.recv().await.unwrap()
    else {
      panic!("expected a turn");
    };

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::ItemDelta {
        event: AgentEvent::MessageChunk {
          text: "woken".into(),
        },
        run,
      },
    );

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::ended(),
        run,
      },
    );
  }

  #[tokio::test]
  async fn usage() {
    let dir = TempDir::new().unwrap();

    let mut opened = Pi.open(open(&dir, "foo")).await.unwrap();

    opened.events.recv().await.unwrap();

    let run = RunId::generate();

    opened
      .session
      .start_turn(TurnInput::new(run, "usage"))
      .unwrap();

    opened.events.recv().await.unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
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
    );
  }
}

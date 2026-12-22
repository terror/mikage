use super::*;

#[derive(Default)]
pub struct Acp;

impl Acp {
  const MCP: &'static str = "mikage";

  const PROBE_TIMEOUT: Duration = Duration::from_mins(2);

  const SIGN_IN_TIMEOUT: Duration = Duration::from_mins(10);

  pub(crate) const WORK: &'static str = "work";

  fn account(status: &v1::AuthStatusResponse) -> Option<String> {
    status
      .accounts
      .iter()
      .find(|account| account.active == Some(true))
      .or_else(|| status.accounts.first())
      .map(|account| account.label.clone())
  }

  async fn authenticate(&self, harness: &Harness, method: &str) -> Result {
    let Connection { mut agent, .. } =
      self.connect(harness, Stdio::null()).await?;

    let response = agent
      .client
      .request(v1::AuthenticateRequest::new(method.to_owned()))
      .await;

    agent.kill().await.ok();

    response?;

    Ok(())
  }

  fn capabilities(capabilities: &v1::AgentCapabilities) -> Capabilities {
    let prompt = &capabilities.prompt_capabilities;

    let mcp = &capabilities.mcp_capabilities;

    [
      (Capability::AudioPrompts, prompt.audio),
      (Capability::EmbeddedContext, prompt.embedded_context),
      (Capability::ImagePrompts, prompt.image),
      (
        Capability::ListSessions,
        capabilities.session_capabilities.list.is_some(),
      ),
      (Capability::LoadSession, capabilities.load_session),
      (Capability::McpHttp, mcp.http),
      (Capability::McpSse, mcp.sse),
    ]
    .into_iter()
    .filter_map(|(capability, supported)| supported.then_some(capability))
    .collect()
  }

  fn catalog(
    options: Option<Vec<v1::SessionConfigOption>>,
    modes: Option<v1::SessionModeState>,
  ) -> (Vec<ConfigOption>, Option<v1::SessionModeState>) {
    match options {
      Some(options) => (options.normalize(), None),
      None => (
        modes
          .clone()
          .map(Normalize::normalize)
          .into_iter()
          .collect(),
        modes,
      ),
    }
  }

  pub async fn connect(
    &self,
    harness: &Harness,
    stderr: impl Into<Stdio>,
  ) -> Result<Connection> {
    let agent =
      Agent::spawn(&harness.program, &harness.args, &harness.env, stderr)?;

    let response = agent
      .client
      .request(
        v1::InitializeRequest::new(ProtocolVersion::V1)
          .client_capabilities(
            v1::ClientCapabilities::new()
              .auth(v1::AuthCapabilities::new().terminal(true)),
          )
          .client_info(v1::Implementation::new(
            "mikage",
            env!("CARGO_PKG_VERSION"),
          )),
      )
      .await?;

    ensure! {
      response.protocol_version == ProtocolVersion::V1,
      error::UnsupportedProtocolVersion {
        actual: response.protocol_version,
      },
    }

    Ok(Connection {
      agent,
      auth: response
        .auth_methods
        .iter()
        .map(|method| AuthMethod {
          description: method.description().map(Into::into),
          id: method.id().0.to_string(),
          kind: match method {
            v1::AuthMethod::Terminal(terminal) => AuthKind::Terminal {
              command: command_line(
                terminal
                  .env
                  .iter()
                  .collect::<BTreeMap<&String, &String>>()
                  .into_iter()
                  .map(|(key, value)| (key.as_str(), value.as_str())),
                harness
                  .argv()
                  .chain(terminal.args.iter().map(String::as_str)),
              ),
            },
            _ => AuthKind::Agent,
          },
          name: method.name().into(),
        })
        .collect(),
      capabilities: Self::capabilities(&response.agent_capabilities),
      status: response.agent_capabilities.auth.status.is_some(),
      unprompted: response
        .agent_capabilities
        .meta
        .is_some_and(|meta| meta.contains_key("claudeCode")),
      version: response.agent_info.map(|info| info.version),
    })
  }

  async fn inspect(&self, harness: &Harness) -> Result<Probe> {
    let Connection {
      mut agent,
      auth,
      status,
      version,
      ..
    } = self.connect(harness, Stdio::null()).await?;

    let status = if status {
      agent
        .client
        .request(v1::AuthStatusRequest::new())
        .await
        .ok()
    } else {
      None
    };

    let probe = Probe {
      account: status.as_ref().and_then(Self::account),
      auth,
      message: None,
      options: Vec::new(),
      status: ProbeStatus::Unauthenticated,
      support: None,
      version,
    };

    if status
      .is_some_and(|status| status.state == v1::AuthState::Unauthenticated)
    {
      agent.kill().await.ok();
      return Ok(probe);
    }

    let response = agent
      .client
      .request(v1::NewSessionRequest::new(std::env::temp_dir()))
      .await;

    agent.kill().await.ok();

    Ok(match response {
      Ok(response) => Probe {
        options: Self::catalog(response.config_options, response.modes).0,
        status: ProbeStatus::Ready,
        ..probe
      },
      Err(error) if error.unauthenticated() => probe,
      Err(error) => Probe {
        message: Some(ErrorChain(&error).to_string()),
        status: ProbeStatus::Warning,
        ..probe
      },
    })
  }

  fn mcp(capabilities: &Capabilities, mcp: Mcp) -> v1::McpServer {
    if capabilities.contains(Capability::McpHttp) {
      return v1::McpServer::Http(
        v1::McpServerHttp::new(Self::MCP, mcp.url).headers(vec![
          v1::HttpHeader::new("Authorization", format!("Bearer {}", mcp.token)),
        ]),
      );
    }

    v1::McpServer::Stdio(
      v1::McpServerStdio::new(Self::MCP, mcp.bridge)
        .args(vec!["mcp-bridge".into()])
        .env(vec![
          v1::EnvVariable::new(Mcp::TOKEN, mcp.token),
          v1::EnvVariable::new(Mcp::URL, mcp.url),
        ]),
    )
  }

  async fn ready(&self, harness: Harness) -> Probe {
    let (status, message) =
      match tokio::time::timeout(Self::PROBE_TIMEOUT, self.inspect(&harness))
        .await
      {
        Ok(Ok(probe)) => return probe,
        Ok(Err(error)) if error.missing() => {
          (ProbeStatus::Missing, ErrorChain(&error).to_string())
        }
        Ok(Err(error)) => (ProbeStatus::Error, ErrorChain(&error).to_string()),
        Err(_) => (
          ProbeStatus::Error,
          mikage_provider::error::StartTimeout {
            harness: harness.name,
            timeout: Self::PROBE_TIMEOUT,
          }
          .build()
          .to_string(),
        ),
      };

    Probe {
      account: None,
      auth: Vec::new(),
      message: Some(message),
      options: Vec::new(),
      status,
      support: None,
      version: None,
    }
  }

  pub(crate) async fn start(&self, request: OpenSession) -> Result<Opened> {
    let log = File::create(&request.log).context(error::LogCreate {
      path: request.log.clone(),
    })?;

    let Connection {
      mut agent,
      capabilities,
      unprompted,
      ..
    } = self.connect(&request.harness, log).await?;

    let instructions = request
      .mcp
      .as_ref()
      .filter(|_| request.harness.instructions == Instructions::Prompt)
      .map(|mcp| mcp.instructions.clone());

    let servers = request
      .mcp
      .map(|mcp| Self::mcp(&capabilities, mcp))
      .into_iter()
      .collect::<Vec<v1::McpServer>>();

    let meta = unprompted.then(Notice::request);

    let loaded = match request.resume {
      Some(resume) if capabilities.contains(Capability::LoadSession) => {
        match agent
          .client
          .request(
            v1::LoadSessionRequest::new(
              resume.native.clone(),
              request.cwd.clone(),
            )
            .mcp_servers(servers.clone())
            .meta(meta.clone()),
          )
          .await
        {
          Ok(response) => {
            Some((resume, response.config_options, response.modes))
          }
          Err(error) => {
            eprintln!(
              "error: failed to load session `{}`: {}",
              resume.native,
              ErrorChain(&error),
            );

            None
          }
        }
      }
      _ => None,
    };

    agent.inbox.skip_history();

    let preamble = if loaded.is_some() {
      Vec::new()
    } else {
      instructions.into_iter().chain(request.history).collect()
    };

    let (resume, options, modes) = if let Some(loaded) = loaded {
      loaded
    } else {
      let response = agent
        .client
        .request(
          v1::NewSessionRequest::new(request.cwd)
            .mcp_servers(servers)
            .meta(meta),
        )
        .await?;

      (
        Resume {
          cost: None,
          native: response.session_id.0.to_string(),
        },
        response.config_options,
        response.modes,
      )
    };

    let (options, modes) = Self::catalog(options, modes);

    let capabilities = capabilities
      .into_iter()
      .chain((!options.is_empty()).then_some(Capability::Configure))
      .collect::<Capabilities>();

    let (events, receiver) = mpsc::unbounded_channel();

    Ok(Opened {
      events: receiver,
      native: resume.native.clone(),
      options,
      session: Box::new(AcpSession::spawn(
        agent,
        capabilities,
        events,
        resume,
        modes,
        preamble,
        unprompted,
      )),
    })
  }

  async fn write(
    &self,
    harness: &Harness,
    Generation { model, prompt, .. }: Generation,
  ) -> Result<String> {
    let model = model.or_else(|| harness.text.as_ref()?.model.clone());

    let dir = TempDir::new().context(error::TempDir)?;

    let root = Utf8PathBuf::try_from(dir.path().to_path_buf())
      .map_err(FromPathBufError::into_io_error)
      .context(error::TempDir)?;

    fs::create_dir(root.join(Self::WORK)).context(error::TempDir)?;

    if let Some(command) = &harness.text {
      let reply = OneShot {
        command,
        env: &harness.env,
        model: model.as_deref(),
        prompt: &prompt,
        root: &root,
      }
      .run()
      .await;

      match reply {
        Err(error) if error.missing() => {}
        reply => return reply,
      }
    }

    Throwaway {
      acp: self,
      harness,
      model: model.as_deref(),
      prompt,
      root: &root,
    }
    .run()
    .await
  }
}

impl Driver for Acp {
  fn open(
    &self,
    request: OpenSession,
  ) -> BoxFuture<'_, mikage_provider::Result<Opened>> {
    Box::pin(async move {
      let harness = request.harness.name.clone();

      match self.start(request).await {
        Err(error) if error.unauthenticated() => {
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
    method: String,
  ) -> BoxFuture<'_, mikage_provider::Result> {
    Box::pin(async move {
      tokio::time::timeout(
        Self::SIGN_IN_TIMEOUT,
        self.authenticate(&harness, &method),
      )
      .await
      .boxed()
      .and_then(ResultExt::boxed)
      .context(mikage_provider::error::SignIn {
        harness: harness.name,
        method,
      })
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
    camino::Utf8PathBuf,
    mikage_protocol::Exposure,
    mikage_provider::{DriverKind, Versions},
    tempfile::TempDir,
  };

  #[test]
  fn mcp() {
    #[track_caller]
    fn case(capabilities: &[Capability], expected: &serde_json::Value) {
      assert_eq!(
        serde_json::to_value(Acp::mcp(
          &capabilities.iter().copied().collect(),
          Mcp {
            bridge: "/foo".into(),
            instructions: "qux".into(),
            token: "bar".into(),
            url: "baz".into(),
          },
        ))
        .unwrap(),
        *expected,
      );
    }

    case(
      &[Capability::McpHttp],
      &serde_json::json!({
        "type": "http",
        "name": "mikage",
        "url": "baz",
        "headers": [{"name": "Authorization", "value": "Bearer bar"}],
      }),
    );

    case(
      &[],
      &serde_json::json!({
        "name": "mikage",
        "command": "/foo",
        "args": ["mcp-bridge"],
        "env": [
          {"name": "MIKAGE_MCP_TOKEN", "value": "bar"},
          {"name": "MIKAGE_MCP_URL", "value": "baz"},
        ],
      }),
    );
  }

  const AGENT: &str = include_str!("../../../tests/fake-agent.sh");

  fn fake(key: &str, value: &str) -> Harness {
    Harness {
      args: vec!["-c".into(), AGENT.into()],
      driver: DriverKind::Acp,
      enabled: true,
      env: [(key.into(), value.into())].into(),
      exposure: Exposure::Direct,
      instructions: Instructions::Prompt,
      label: "foo".into(),
      name: "foo".parse().unwrap(),
      program: "sh".into(),
      text: None,
      versions: Versions::default(),
    }
  }

  fn initialize(result: &str) -> Harness {
    fake("FAKE_AGENT_INITIALIZE", result)
  }

  fn open(dir: &TempDir, harness: Harness) -> OpenSession {
    OpenSession {
      cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
      harness,
      history: None,
      log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
      mcp: None,
      resume: None,
    }
  }

  #[tokio::test]
  async fn conformance() {
    let dir = TempDir::new().unwrap();

    mikage_provider::conformance(
      &Acp,
      open(
        &dir,
        initialize(
          r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true,"promptCapabilities":{"image":true}}}"#,
        ),
      ),
    )
    .await;
  }

  #[tokio::test]
  async fn connect() {
    let connection = Acp
      .connect(
      &initialize(
        r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true,"promptCapabilities":{"image":true}}}"#,
      ),
      Stdio::null(),
    )
    .await
    .unwrap();

    assert_eq!(
      connection.capabilities,
      [Capability::ImagePrompts, Capability::LoadSession]
        .into_iter()
        .collect(),
    );
  }

  #[tokio::test]
  async fn generate() {
    async fn case(
      harness: Harness,
      model: Option<&str>,
      prompt: &str,
      expected: Result<&str, &str>,
    ) {
      assert_eq!(
        Acp
          .generate(
            &harness,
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

    fn command(args: &[&str], model: Option<&str>) -> Harness {
      Harness {
        text: Some(TextCommand {
          args: ["-c", AGENT, "text"]
            .iter()
            .chain(args)
            .map(|arg| (*arg).into())
            .collect(),
          model: model.map(Into::into),
          program: "sh".into(),
        }),
        ..initialize(r#"{"protocolVersion":1}"#)
      }
    }

    case(
      command(&[], None),
      None,
      "foo",
      Ok(r#"{"title":"Foo bar"}"#),
    )
    .await;

    case(
      command(&["--model", "{model}"], Some("bar")),
      Some("baz"),
      "model",
      Ok(r#"{"model":"baz"}"#),
    )
    .await;

    case(
      command(
        &["--model", "{model}", "--output-last-message", "{output}"],
        Some("bar"),
      ),
      None,
      "model",
      Ok(r#"{"model":"bar"}"#),
    )
    .await;

    case(
      command(&[], None),
      None,
      "fail",
      Err(
        "failed to generate text with `foo`: `sh` failed with exit status: 1: foo",
      ),
    )
    .await;

    case(
      Harness {
        text: Some(TextCommand {
          args: Vec::new(),
          model: None,
          program: "/foo".into(),
        }),
        ..initialize(r#"{"protocolVersion":1}"#)
      },
      None,
      "foo",
      Ok("bar"),
    )
    .await;

    case(
      initialize(r#"{"protocolVersion":1}"#),
      None,
      "ask",
      Ok("ask"),
    )
    .await;

    case(
      initialize(r#"{"protocolVersion":1}"#),
      None,
      "crash",
      Err("failed to generate text with `foo`: turn failed: session ended"),
    )
    .await;

    for (model, expected) in [(Some("baz"), "baz"), (Some("qux"), "foo")] {
      case(
        fake("FAKE_AGENT_CATEGORY", "model"),
        model,
        "option",
        Ok(expected),
      )
      .await;
    }

    case(
      fake("FAKE_AGENT_ERROR", r#"{"code":-32603,"message":"foo"}"#),
      None,
      "foo",
      Err(
        "failed to generate text with `foo`: agent returned error for `session/new`: foo",
      ),
    )
    .await;
  }

  #[tokio::test(start_paused = true)]
  async fn generate_timeout() {
    assert_eq!(
      Acp
        .generate(
          &Harness {
            text: Some(TextCommand {
              args: vec!["-c".into(), AGENT.into(), "text".into()],
              model: None,
              program: "sh".into(),
            }),
            ..initialize(r#"{"protocolVersion":1}"#)
          },
          Generation {
            model: None,
            prompt: "hang".into(),
            timeout: Duration::from_mins(1),
          },
        )
        .await
        .unwrap_err()
        .to_string(),
      "`foo` did not generate text within 60 seconds",
    );
  }

  #[tokio::test]
  async fn instructions() {
    async fn case(instructions: Instructions, expected: [&str; 2]) {
      let dir = TempDir::new().unwrap();

      let Opened {
        mut events,
        session,
        ..
      } = Acp
        .open(OpenSession {
          cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
          harness: Harness {
            instructions,
            ..initialize(r#"{"protocolVersion":1}"#)
          },
          history: None,
          log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
          mcp: Some(Mcp {
            bridge: "/foo".into(),
            instructions: "qux".into(),
            token: "bar".into(),
            url: "baz".into(),
          }),
          resume: None,
        })
        .await
        .unwrap();

      for expected in expected {
        let run = RunId::generate();

        session.start_turn(TurnInput::new(run, "echo")).unwrap();

        assert_eq!(
          events.recv().await.unwrap(),
          ProviderEvent::ItemDelta {
            event: AgentEvent::MessageChunk {
              text: expected.into(),
            },
            run,
          },
        );

        events.recv().await.unwrap();
      }
    }

    case(Instructions::Prompt, ["qux echo", "echo"]).await;
    case(Instructions::Server, ["echo", "echo"]).await;
  }

  #[tokio::test]
  async fn interrupt() {
    let dir = TempDir::new().unwrap();

    let Opened {
      mut events,
      session,
      ..
    } = Acp
      .open(open(&dir, initialize(r#"{"protocolVersion":1}"#)))
      .await
      .unwrap();

    let run = RunId::generate();

    session.start_turn(TurnInput::new(run, "ask")).unwrap();

    events.recv().await.unwrap();

    let ProviderEvent::RequestOpened { request, .. } =
      events.recv().await.unwrap()
    else {
      panic!("expected a request");
    };

    session.interrupt(run).unwrap();

    let ended = |run| ProviderEvent::TurnEnded {
      outcome: TurnOutcome::cancelled(),
      run,
    };

    assert_eq!(events.recv().await.unwrap(), ended(run));

    assert_eq!(
      session
        .respond(request, ApprovalResponse::Declined)
        .await
        .unwrap_err()
        .to_string(),
      format!("request `{request}` is not open"),
    );

    let run = RunId::generate();

    session.start_turn(TurnInput::new(run, "late")).unwrap();

    events.recv().await.unwrap();

    session.interrupt(run).unwrap();

    assert_eq!(events.recv().await.unwrap(), ended(run));
  }

  #[tokio::test]
  async fn modes() {
    let dir = TempDir::new().unwrap();

    let option = |current: &str| ConfigOption {
      category: Some(Category::Mode),
      current: current.into(),
      id: "mode".into(),
      name: "Mode".into(),
      values: vec![
        ConfigValue {
          name: "Foo".into(),
          value: "foo".into(),
        },
        ConfigValue {
          name: "Baz".into(),
          value: "baz".into(),
        },
      ],
    };

    let Opened {
      mut events,
      options,
      session,
      ..
    } = Acp
      .open(open(&dir, fake(
          "FAKE_AGENT_MODES",
          r#"{"currentModeId":"foo","availableModes":[{"id":"foo","name":"Foo"},{"id":"baz","name":"Baz"}]}"#,
        )))
      .await
      .unwrap();

    assert_eq!(options, [option("foo")]);

    assert_eq!(
      session
        .configure("mode".into(), "baz".into())
        .await
        .unwrap(),
      [option("baz")],
    );

    session
      .start_turn(TurnInput::new(RunId::generate(), "mode foo"))
      .unwrap();

    assert_eq!(
      events.recv().await.unwrap(),
      ProviderEvent::Configured {
        options: vec![option("foo")],
      },
    );
  }

  #[tokio::test]
  async fn open_unauthenticated() {
    let dir = TempDir::new().unwrap();

    let error = Acp
      .open(OpenSession {
        cwd: "/".into(),
        harness: fake("FAKE_AGENT_ERROR", r#"{"code":-32000,"message":"foo"}"#),
        history: None,
        log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
        mcp: None,
        resume: None,
      })
      .await
      .err()
      .unwrap();

    assert_eq!(error.to_string(), "`foo` is not signed in");
  }

  #[tokio::test]
  async fn probe() {
    #[track_caller]
    fn probe(
      status: ProbeStatus,
      message: Option<&str>,
      version: Option<&str>,
    ) -> Probe {
      Probe {
        account: None,
        auth: Vec::new(),
        message: message.map(Into::into),
        options: Vec::new(),
        status,
        support: None,
        version: version.map(Into::into),
      }
    }

    assert_eq!(
      Acp
        .probe(&initialize(
          r#"{"protocolVersion":1,"agentInfo":{"name":"foo","version":"1.2.3"},"authMethods":[{"id":"bar","name":"Bar","description":"baz"},{"type":"terminal","id":"qux","name":"Qux","args":["--login"],"env":{"FOO":"bar baz"}}]}"#,
        ))
        .await,
      Probe {
        auth: vec![
          AuthMethod {
            description: Some("baz".into()),
            id: "bar".into(),
            kind: AuthKind::Agent,
            name: "Bar".into(),
          },
          AuthMethod {
            description: None,
            id: "qux".into(),
            kind: AuthKind::Terminal {
              command: command_line(
                [("FOO", "bar baz")],
                ["sh", "-c", AGENT, "--login"],
              ),
            },
            name: "Qux".into(),
          },
        ],
        options: vec![ConfigOption {
          category: None,
          current: "foo".into(),
          id: "foo".into(),
          name: "bar".into(),
          values: vec![
            ConfigValue {
              name: "Foo".into(),
              value: "foo".into(),
            },
            ConfigValue {
              name: "Baz".into(),
              value: "baz".into(),
            },
          ],
        }],
        ..probe(ProbeStatus::Ready, None, Some("1.2.3"))
      },
    );

    assert_eq!(
      Acp
        .probe(&fake(
          "FAKE_AGENT_ERROR",
          r#"{"code":-32000,"message":"foo"}"#
        ))
        .await,
      probe(ProbeStatus::Unauthenticated, None, None),
    );

    assert_eq!(
      Acp
        .probe(&fake(
          "FAKE_AGENT_ERROR",
          r#"{"code":-32603,"message":"foo"}"#
        ))
        .await,
      probe(
        ProbeStatus::Warning,
        Some("agent returned error for `session/new`: foo"),
        None,
      ),
    );

    assert_eq!(
      Acp.probe(&initialize(r#"{"protocolVersion":0}"#)).await,
      probe(
        ProbeStatus::Error,
        Some("unsupported protocol version `0`"),
        None,
      ),
    );

    assert_eq!(
      Acp
        .probe(&Harness {
          program: "/foo".into(),
          ..initialize("{}")
        })
        .await,
      probe(
        ProbeStatus::Missing,
        Some(
          "failed to spawn agent `/foo`: No such file or directory (os error 2)"
        ),
        None,
      ),
    );
  }

  #[tokio::test]
  async fn probe_account() {
    let dir = TempDir::new().unwrap();

    let path = dir.path().join("foo");

    let harness = fake("FAKE_AGENT_AUTH", path.to_str().unwrap());

    let probe = Acp.probe(&harness).await;

    assert_eq!(
      (probe.account, probe.status),
      (None, ProbeStatus::Unauthenticated),
    );

    std::fs::write(&path, "").unwrap();

    let probe = Acp.probe(&harness).await;

    assert_eq!(
      (probe.account, probe.status),
      (Some("foo".into()), ProbeStatus::Ready),
    );
  }

  #[tokio::test]
  async fn open_error() {
    let dir = TempDir::new().unwrap();

    let error = Acp
      .open(OpenSession {
        cwd: "/".into(),
        harness: initialize(r#"{"protocolVersion":0}"#),
        history: None,
        log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
        mcp: None,
        resume: None,
      })
      .await
      .err()
      .unwrap();

    assert_eq!(error.to_string(), "failed to open session with `foo`");

    assert_eq!(
      std::error::Error::source(&error).unwrap().to_string(),
      "unsupported protocol version `0`",
    );
  }

  #[tokio::test]
  async fn resume() {
    let dir = TempDir::new().unwrap();

    let mut opened = Acp
      .open(OpenSession {
        resume: Some(Resume {
          cost: None,
          native: "foo".into(),
        }),
        ..open(
          &dir,
          initialize(
            r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}"#,
          ),
        )
      })
      .await
      .unwrap();

    assert_eq!(
      opened.events.recv().await.unwrap(),
      ProviderEvent::Commands {
        commands: vec![SlashCommand {
          description: "bar".into(),
          hint: None,
          name: "foo".into(),
        }],
      },
    );
  }

  #[tokio::test]
  async fn unprompted() {
    let dir = TempDir::new().unwrap();

    let Opened {
      mut events,
      session,
      ..
    } = Acp
      .open(open(&dir, fake("FAKE_AGENT_CATEGORY", "")))
      .await
      .unwrap();

    let chunk = |run, text: &str| ProviderEvent::ItemDelta {
      event: AgentEvent::MessageChunk { text: text.into() },
      run,
    };

    let ended = |run| ProviderEvent::TurnEnded {
      outcome: TurnOutcome::ended(),
      run,
    };

    let cancelled = |run| ProviderEvent::TurnEnded {
      outcome: TurnOutcome::cancelled(),
      run,
    };

    let used = |run, amount| ProviderEvent::Used {
      run,
      usage: Usage {
        context: Some(ContextWindow {
          size: 200_000,
          used: 53_000,
        }),
        cost: Some(Cost {
          amount,
          currency: "USD".into(),
        }),
        model: Some("foo".into()),
        ..Usage::default()
      },
    };

    for scenario in ["once", "hold", "stuck"] {
      let run = RunId::generate();

      session
        .start_turn(TurnInput::new(run, format!("wake {scenario}")))
        .unwrap();

      assert_eq!(events.recv().await.unwrap(), chunk(run, "bar"));

      assert_eq!(
        events.recv().await.unwrap(),
        ProviderEvent::Jobs {
          jobs: vec![Job {
            id: "foo".into(),
            kind: JobKind::Command,
            started: Some(Timestamp::from(1)),
            title: "baz".into(),
          }],
        },
      );

      assert_eq!(events.recv().await.unwrap(), ended(run));

      session.configure("foo".into(), "baz".into()).await.unwrap();

      assert_eq!(
        events.recv().await.unwrap(),
        ProviderEvent::Jobs { jobs: Vec::new() },
      );

      let ProviderEvent::TurnStarted { notice, run } =
        events.recv().await.unwrap()
      else {
        panic!("expected a turn");
      };

      assert_eq!(notice.as_deref(), Some("baz"));

      assert_eq!(
        events.recv().await.unwrap(),
        ProviderEvent::ItemDelta {
          event: AgentEvent::ToolCall {
            detail: ToolDetail {
              kind: ToolKind::Read,
              ..ToolDetail::default()
            },
            id: "foo".into(),
            status: ToolCallStatus::Completed,
            title: "Read foo".into(),
          },
          run,
        },
      );

      match scenario {
        "once" => {
          assert_eq!(events.recv().await.unwrap(), chunk(run, "woken"));
          assert_eq!(events.recv().await.unwrap(), used(run, 0.5));
          assert_eq!(events.recv().await.unwrap(), ended(run));
        }
        "hold" => {
          let next = RunId::generate();

          session.start_turn(TurnInput::new(next, "foo")).unwrap();

          session.interrupt(run).unwrap();

          assert_eq!(events.recv().await.unwrap(), chunk(run, "stopped"));
          assert_eq!(events.recv().await.unwrap(), used(run, 0.0));
          assert_eq!(events.recv().await.unwrap(), cancelled(run));
          assert_eq!(events.recv().await.unwrap(), chunk(next, "bar"));
          assert_eq!(events.recv().await.unwrap(), ended(next));
        }
        _ => {
          session.interrupt(run).unwrap();

          session.interrupt(run).unwrap();

          assert_eq!(events.recv().await.unwrap(), cancelled(run));
        }
      }
    }
  }

  #[tokio::test]
  async fn usage() {
    let dir = TempDir::new().unwrap();

    let Opened {
      mut events,
      session,
      ..
    } = Acp
      .open(open(&dir, fake("FAKE_AGENT_CATEGORY", "")))
      .await
      .unwrap();

    for (text, cost) in [
      ("usage 0.5", Some(0.5)),
      ("usage 0.75", Some(0.25)),
      ("usage 0.5", Some(0.5)),
      ("usage", None),
    ] {
      let run = RunId::generate();

      session.start_turn(TurnInput::new(run, text)).unwrap();

      let mut used = Vec::new();

      loop {
        match events.recv().await.unwrap() {
          ProviderEvent::TurnEnded { .. } => break,
          ProviderEvent::Used { run, usage } => used.push((run, usage)),
          _ => {}
        }
      }

      assert_eq!(
        used,
        [(
          run,
          Usage {
            context: Some(ContextWindow {
              size: 200_000,
              used: 53_000,
            }),
            cost: cost.map(|amount| Cost {
              amount,
              currency: "USD".into(),
            }),
            model: Some("foo".into()),
            tokens: Tokens {
              cache_read: 8,
              cache_write: 16,
              input: 2,
              output: 4,
              reasoning: 0,
            },
          },
        )],
      );
    }

    session
      .start_turn(TurnInput::new(RunId::generate(), "quota"))
      .unwrap();

    let mut used = Vec::new();

    loop {
      match events.recv().await.unwrap() {
        ProviderEvent::TurnEnded { .. } => break,
        ProviderEvent::Quota { quota } => used.extend(
          quota
            .pools
            .iter()
            .flat_map(|pool| &pool.meters)
            .filter_map(|meter| meter.used),
        ),
        _ => {}
      }
    }

    assert_eq!(used, [1.0, 1.0, 2.0]);
  }
}

use super::*;

#[derive(Default)]
pub struct Acp {
  spawner: Spawner,
}

impl Acp {
  pub(crate) const MCP: &'static str = "mikage";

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
      self.connect(harness, Stderr::Null).await?;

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
    stderr: Stderr,
  ) -> Result<Connection> {
    let agent = Agent::spawn(
      &self.spawner,
      &harness.program,
      &harness.args,
      &harness.env,
      stderr,
    )?;

    let response = agent
      .client
      .request(
        v1::InitializeRequest::new(ProtocolVersion::V1)
          .client_capabilities(
            v1::ClientCapabilities::new()
              .auth(v1::AuthCapabilities::new().terminal(true))
              .session(
                v1::ClientSessionCapabilities::new()
                  .compaction(v1::CompactionCapabilities::new()),
              ),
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
    } = self.connect(harness, Stderr::Null).await?;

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
      version,
      ..Probe::new(ProbeStatus::Unauthenticated)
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

  #[must_use]
  pub fn new(spawner: Spawner) -> Self {
    Self { spawner }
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
      message: Some(message),
      ..Probe::new(status)
    }
  }

  fn server(
    capabilities: &Capabilities,
    server: McpServer,
  ) -> Option<v1::McpServer> {
    match server {
      McpServer::Http { headers, name, url } => {
        capabilities.contains(Capability::McpHttp).then(|| {
          v1::McpServer::Http(
            v1::McpServerHttp::new(name.to_string(), url).headers(
              headers
                .into_iter()
                .map(|(name, value)| v1::HttpHeader::new(name, value))
                .collect(),
            ),
          )
        })
      }
      McpServer::Stdio {
        args,
        command,
        env,
        name,
      } => Some(v1::McpServer::Stdio(
        v1::McpServerStdio::new(name.to_string(), command)
          .args(args)
          .env(
            env
              .into_iter()
              .map(|(name, value)| v1::EnvVariable::new(name, value))
              .collect(),
          ),
      )),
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
    } = self.connect(&request.harness, Stderr::File(log)).await?;

    let instructions = request
      .mcp
      .as_ref()
      .filter(|_| request.harness.instructions == Instructions::Prompt)
      .map(|mcp| mcp.instructions.clone());

    let servers = request
      .mcp
      .map(|mcp| Self::mcp(&capabilities, mcp))
      .into_iter()
      .chain(
        request
          .servers
          .into_iter()
          .filter_map(|server| Self::server(&capabilities, server)),
      )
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

    let (turns, events) = Turns::new();

    Ok(Opened {
      events,
      native: resume.native.clone(),
      options,
      session: Box::new(AcpSession::spawn(
        agent,
        capabilities,
        turns,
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
        spawner: &self.spawner,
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
    super::{fake::Fake, *},
    camino::Utf8PathBuf,
    mikage_protocol::Exposure,
    mikage_provider::{DriverKind, Exchange, Versions},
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

  #[test]
  fn server() {
    #[track_caller]
    fn case(
      capabilities: &[Capability],
      server: McpServer,
      expected: &serde_json::Value,
    ) {
      assert_eq!(
        serde_json::to_value(Acp::server(
          &capabilities.iter().copied().collect(),
          server,
        ))
        .unwrap(),
        *expected,
      );
    }

    let stdio = || McpServer::Stdio {
      args: vec!["bar".into()],
      command: "baz".into(),
      env: [("QUX".into(), "quux".into())].into(),
      name: "foo".parse().unwrap(),
    };

    let http = || McpServer::Http {
      headers: [("Bar".into(), "baz".into())].into(),
      name: "foo".parse().unwrap(),
      url: "https://qux".into(),
    };

    case(
      &[],
      stdio(),
      &serde_json::json!({
        "name": "foo",
        "command": "baz",
        "args": ["bar"],
        "env": [{"name": "QUX", "value": "quux"}],
      }),
    );

    case(
      &[Capability::McpHttp],
      http(),
      &serde_json::json!({
        "type": "http",
        "name": "foo",
        "url": "https://qux",
        "headers": [{"name": "Bar", "value": "baz"}],
      }),
    );

    case(&[Capability::McpSse], http(), &serde_json::Value::Null);
  }

  fn fake(key: &str, value: &str) -> Harness {
    Harness {
      args: Vec::new(),
      driver: DriverKind::Acp,
      enabled: true,
      env: [(key.into(), value.into())].into(),
      exposure: Exposure::Direct,
      instructions: Instructions::Prompt,
      label: "foo".into(),
      name: "foo".parse().unwrap(),
      program: Fake::PROGRAM.into(),
      text: None,
      versions: Versions::default(),
    }
  }

  fn initialize(result: &str) -> Harness {
    fake("FAKE_AGENT_INITIALIZE", result)
  }

  #[tokio::test]
  async fn compaction() {
    let mut exchange =
      Exchange::open(&Fake::acp(), fake("FAKE_AGENT_CATEGORY", "")).await;

    let run = exchange.prompt("compact");

    exchange
      .expect([
        ProviderEvent::ItemDelta {
          event: AgentEvent::Compaction {
            id: "foo".into(),
            state: CompactionState::Running,
          },
          run,
        },
        ProviderEvent::ItemDelta {
          event: AgentEvent::Compaction {
            id: "foo".into(),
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
        ProviderEvent::Used {
          run,
          usage: Usage {
            context: Some(ContextWindow {
              size: 200_000,
              used: 8_000,
            }),
            ..Usage::default()
          },
        },
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn retry() {
    let mut exchange =
      Exchange::open(&Fake::acp(), fake("FAKE_AGENT_CATEGORY", "")).await;

    let retry =
      |run, attempt, limit, reason: &str, state| ProviderEvent::ItemDelta {
        event: AgentEvent::Retry(Retry {
          attempt,
          limit,
          reason: reason.into(),
          state,
        }),
        run,
      };

    let retrying = RetryState::Retrying { wait: Some(2000) };

    let run = exchange.prompt("retry");

    exchange
      .expect([
        retry(run, 1, Some(3), "HTTP 529 (overloaded)", retrying),
        Exchange::says(run, "bar"),
        retry(
          run,
          1,
          Some(3),
          "HTTP 529 (overloaded)",
          RetryState::Recovered,
        ),
        Exchange::says(run, "baz"),
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    let run = exchange.prompt("exhaust");

    exchange
      .expect([
        retry(run, 1, Some(3), "HTTP 529 (overloaded)", retrying),
        Exchange::says(run, "bar"),
        retry(run, 1, Some(3), "HTTP 529 (overloaded)", RetryState::Failed),
        Exchange::ended(
          run,
          TurnOutcome::Failed {
            message: "agent returned error for `session/prompt`: foo".into(),
          },
        ),
      ])
      .await;

    let run = exchange.prompt("reconnect");

    let waiting = RetryState::Retrying { wait: None };

    exchange
      .expect([
        retry(run, 2, Some(5), "foo", waiting),
        retry(run, 3, None, "Waiting", waiting),
        Exchange::says(run, "bar"),
        retry(run, 3, None, "Waiting", RetryState::Recovered),
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn conformance() {
    mikage_provider::conformance(
      &Fake::acp(),
      initialize(
        r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true,"promptCapabilities":{"image":true}}}"#,
      ),
      &[],
      &["foo"],
      "agent returned error for `session/prompt`: unknown scenario `qux`",
    )
    .await;
  }

  #[tokio::test]
  async fn connect() {
    let connection = Fake::acp()
      .connect(
      &initialize(
        r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true,"promptCapabilities":{"image":true}}}"#,
      ),
      Stderr::Null,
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
        Fake::acp()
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
          args: ["text"]
            .iter()
            .chain(args)
            .map(|arg| (*arg).into())
            .collect(),
          model: model.map(Into::into),
          program: Fake::PROGRAM.into(),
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
        "failed to generate text with `foo`: `fake-agent` failed with exit status: 1: foo",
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
      Fake::acp()
        .generate(
          &Harness {
            text: Some(TextCommand {
              args: vec!["text".into()],
              model: None,
              program: Fake::PROGRAM.into(),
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
      let mut exchange = Exchange::open_with(
        &Fake::acp(),
        Harness {
          instructions,
          ..initialize(r#"{"protocolVersion":1}"#)
        },
        |open| OpenSession {
          mcp: Some(Mcp {
            bridge: "/foo".into(),
            instructions: "qux".into(),
            token: "bar".into(),
            url: "baz".into(),
          }),
          ..open
        },
      )
      .await;

      for expected in expected {
        let run = exchange.prompt("echo");

        exchange
          .expect([
            Exchange::says(run, expected),
            Exchange::ended(run, TurnOutcome::ended()),
          ])
          .await;
      }

      exchange.close([]).await;
    }

    case(Instructions::Prompt, ["qux echo", "echo"]).await;
    case(Instructions::Server, ["echo", "echo"]).await;
  }

  #[tokio::test]
  async fn interrupt() {
    let mut exchange =
      Exchange::open(&Fake::acp(), initialize(r#"{"protocolVersion":1}"#))
        .await;

    let run = exchange.prompt("ask");

    exchange.expect([Exchange::says(run, "ask")]).await;

    let (request, _) = exchange.asks(run).await;

    exchange.session.interrupt(run).unwrap();

    exchange
      .expect([Exchange::ended(run, TurnOutcome::cancelled())])
      .await;

    exchange.refuses(request).await;

    let run = exchange.prompt("late");

    exchange.expect([Exchange::says(run, "late")]).await;

    exchange.session.interrupt(run).unwrap();

    exchange
      .expect([Exchange::ended(run, TurnOutcome::cancelled())])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn modes() {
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

    let mut exchange = Exchange::open(
      &Fake::acp(),
      fake(
        "FAKE_AGENT_MODES",
        r#"{"currentModeId":"foo","availableModes":[{"id":"foo","name":"Foo"},{"id":"baz","name":"Baz"}]}"#,
      ),
    )
    .await;

    assert_eq!(exchange.options, [option("foo")]);

    assert_eq!(
      exchange
        .session
        .configure("mode".into(), "baz".into())
        .await
        .unwrap(),
      [option("baz")],
    );

    let run = exchange.prompt("mode foo");

    exchange
      .expect([
        ProviderEvent::Configured {
          options: vec![option("foo")],
        },
        Exchange::ended(run, TurnOutcome::ended()),
      ])
      .await;

    exchange.close([]).await;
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
      Fake::acp()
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
                [Fake::PROGRAM, "--login"],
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
      Fake::acp()
        .probe(&fake(
          "FAKE_AGENT_ERROR",
          r#"{"code":-32000,"message":"foo"}"#
        ))
        .await,
      probe(ProbeStatus::Unauthenticated, None, None),
    );

    assert_eq!(
      Fake::acp()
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
      Fake::acp()
        .probe(&initialize(r#"{"protocolVersion":0}"#))
        .await,
      probe(
        ProbeStatus::Error,
        Some("unsupported protocol version `0`"),
        None,
      ),
    );

    assert_eq!(
      Fake::acp()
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

    let probe = Fake::acp().probe(&harness).await;

    assert_eq!(
      (probe.account, probe.status),
      (None, ProbeStatus::Unauthenticated),
    );

    std::fs::write(&path, "").unwrap();

    let probe = Fake::acp().probe(&harness).await;

    assert_eq!(
      (probe.account, probe.status),
      (Some("foo".into()), ProbeStatus::Ready),
    );
  }

  #[tokio::test]
  async fn open_error() {
    async fn case(harness: Harness, expected: &str) {
      let dir = TempDir::new().unwrap();

      let error = Fake::acp()
        .open(OpenSession {
          cwd: "/".into(),
          harness,
          history: None,
          log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
          mcp: None,
          resume: None,
          servers: Vec::new(),
        })
        .await
        .err()
        .unwrap();

      assert_eq!(ErrorChain(&error).to_string(), expected);
    }

    case(
      initialize(r#"{"protocolVersion":0}"#),
      "failed to open session with `foo`: unsupported protocol version `0`",
    )
    .await;

    case(
      fake("FAKE_AGENT_ERROR", r#"{"code":-32000,"message":"foo"}"#),
      "`foo` is not signed in",
    )
    .await;
  }

  #[tokio::test]
  async fn resume() {
    let mut exchange = Exchange::open_with(
      &Fake::acp(),
      initialize(
        r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}"#,
      ),
      |open| OpenSession {
        resume: Some(Resume {
          cost: None,
          native: "foo".into(),
        }),
        ..open
      },
    )
    .await;

    exchange
      .expect([ProviderEvent::Commands {
        commands: vec![SlashCommand {
          description: "bar".into(),
          hint: None,
          name: "foo".into(),
        }],
      }])
      .await;

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn unprompted() {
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

    let mut exchange =
      Exchange::open(&Fake::acp(), fake("FAKE_AGENT_CATEGORY", "")).await;

    for scenario in ["once", "hold", "stuck"] {
      let run = exchange.prompt(&format!("wake {scenario}"));

      exchange
        .expect([
          Exchange::says(run, "bar"),
          ProviderEvent::Jobs {
            jobs: vec![Job {
              id: "foo".into(),
              kind: JobKind::Command,
              started: Some(Timestamp::from(1)),
              title: "baz".into(),
            }],
          },
          Exchange::ended(run, TurnOutcome::ended()),
        ])
        .await;

      exchange
        .session
        .configure("foo".into(), "baz".into())
        .await
        .unwrap();

      exchange
        .expect([ProviderEvent::Jobs { jobs: Vec::new() }])
        .await;

      let run = exchange.wakes(Some("baz")).await;

      exchange
        .expect([ProviderEvent::ItemDelta {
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
        }])
        .await;

      match scenario {
        "once" => {
          exchange
            .expect([
              Exchange::says(run, "woken"),
              used(run, 0.5),
              Exchange::ended(run, TurnOutcome::ended()),
            ])
            .await;
        }
        "hold" => {
          let next = exchange.prompt("foo");

          exchange.session.interrupt(run).unwrap();

          exchange
            .expect([
              Exchange::says(run, "stopped"),
              used(run, 0.0),
              Exchange::ended(run, TurnOutcome::cancelled()),
              Exchange::says(next, "bar"),
              Exchange::ended(next, TurnOutcome::ended()),
            ])
            .await;
        }
        _ => {
          exchange.session.interrupt(run).unwrap();

          exchange.session.interrupt(run).unwrap();

          exchange
            .expect([Exchange::ended(run, TurnOutcome::cancelled())])
            .await;
        }
      }
    }

    exchange.close([]).await;
  }

  #[tokio::test]
  async fn usage() {
    let mut exchange =
      Exchange::open(&Fake::acp(), fake("FAKE_AGENT_CATEGORY", "")).await;

    for (text, cost) in [
      ("usage 0.5", Some(0.5)),
      ("usage 0.75", Some(0.25)),
      ("usage 0.5", Some(0.5)),
      ("usage", None),
    ] {
      let run = exchange.prompt(text);

      exchange
        .expect([
          Exchange::says(run, "bar"),
          ProviderEvent::Used {
            run,
            usage: Usage {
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
          },
          Exchange::ended(run, TurnOutcome::ended()),
        ])
        .await;
    }

    let run = exchange.prompt("quota");

    exchange
      .expect(
        [1.0, 1.0, 2.0]
          .map(|used| ProviderEvent::Quota {
            quota: Quota {
              pools: vec![QuotaPool {
                description: None,
                id: "foo".into(),
                label: Some("Foo".into()),
                meters: vec![QuotaMeter {
                  id: "bar".into(),
                  label: Some("Bar".into()),
                  remaining: None,
                  resets: Some(Timestamp::from(1_798_225_200_000)),
                  unit: None,
                  used: Some(used),
                  window: Some(18_000),
                }],
                state: None,
              }],
            },
          })
          .into_iter()
          .chain([
            Exchange::says(run, "bar"),
            Exchange::ended(run, TurnOutcome::ended()),
          ]),
      )
      .await;

    exchange.close([]).await;
  }
}

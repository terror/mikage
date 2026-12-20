use super::*;

#[derive(Default)]
pub struct Acp {
  group: Option<Arc<ProcessGroup>>,
}

impl Acp {
  const MCP: &'static str = "mikage";

  const PROBE_TIMEOUT: Duration = Duration::from_mins(2);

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
    let agent = Agent::spawn(
      &harness.program,
      &harness.args,
      &harness.env,
      stderr,
      self.group.as_deref(),
    )?;

    let response = agent
      .client
      .request(v1::InitializeRequest::new(ProtocolVersion::V1).client_info(
        v1::Implementation::new("mikage", env!("CARGO_PKG_VERSION")),
      ))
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
          name: method.name().into(),
        })
        .collect(),
      capabilities: Self::capabilities(&response.agent_capabilities),
      version: response.agent_info.map(|info| info.version),
    })
  }

  async fn inspect(&self, harness: &Harness) -> Result<Probe> {
    let Connection {
      mut agent,
      auth,
      version,
      ..
    } = self.connect(harness, Stdio::null()).await?;

    let response = agent
      .client
      .request(v1::NewSessionRequest::new(std::env::temp_dir()))
      .await;

    agent.kill().await.ok();

    let (options, status) = match response {
      Ok(response) => (
        Self::catalog(response.config_options, response.modes).0,
        ProbeStatus::Ready,
      ),
      Err(error) if error.unauthenticated() => {
        (Vec::new(), ProbeStatus::Unauthenticated)
      }
      Err(error) => return Err(error),
    };

    Ok(Probe {
      auth,
      message: None,
      options,
      status,
      version,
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
          v1::EnvVariable::new("MIKAGE_MCP_TOKEN", mcp.token),
          v1::EnvVariable::new("MIKAGE_MCP_URL", mcp.url),
        ]),
    )
  }

  #[must_use]
  pub fn new(group: Arc<ProcessGroup>) -> Self {
    Self { group: Some(group) }
  }

  async fn ready(&self, harness: Harness) -> Probe {
    let error =
      match tokio::time::timeout(Self::PROBE_TIMEOUT, self.inspect(&harness))
        .await
      {
        Ok(Ok(probe)) => return probe,
        Ok(Err(error)) => mikage_provider::chain(&error),
        Err(_) => format!(
          "`{}` did not start within {} seconds",
          harness.name,
          Self::PROBE_TIMEOUT.as_secs(),
        ),
      };

    Probe {
      auth: Vec::new(),
      message: Some(error),
      options: Vec::new(),
      status: ProbeStatus::Error,
      version: None,
    }
  }

  async fn start(&self, request: OpenSession) -> Result<Opened> {
    let log = File::create(&request.log).context(error::LogCreate {
      path: request.log.clone(),
    })?;

    let Connection {
      mut agent,
      capabilities,
      ..
    } = self.connect(&request.harness, log).await?;

    let instructions = request.mcp.as_ref().map(|mcp| mcp.instructions.clone());

    let servers = request
      .mcp
      .map(|mcp| Self::mcp(&capabilities, mcp))
      .into_iter()
      .collect::<Vec<v1::McpServer>>();

    let loaded = match request.resume {
      Some(resume) if capabilities.contains(Capability::LoadSession) => agent
        .client
        .request(
          v1::LoadSessionRequest::new(resume.clone(), request.cwd.clone())
            .mcp_servers(servers.clone()),
        )
        .await
        .ok()
        .map(|response| (resume, response.config_options, response.modes)),
      _ => None,
    };

    agent.inbox.drain();

    let resumed = loaded.is_some();

    let (native, options, modes) = if let Some(loaded) = loaded {
      loaded
    } else {
      let response = agent
        .client
        .request(v1::NewSessionRequest::new(request.cwd).mcp_servers(servers))
        .await?;

      (
        response.session_id.0.to_string(),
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
      native: native.clone(),
      options,
      resumed,
      session: Box::new(AcpSession::spawn(
        agent,
        capabilities,
        events,
        v1::SessionId::new(native),
        instructions.filter(|_| {
          !resumed && request.harness.instructions == Instructions::Prompt
        }),
        modes,
      )),
    })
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
}

#[cfg(test)]
mod tests {
  use {
    super::*, camino::Utf8PathBuf, mikage_protocol::Exposure,
    mikage_provider::DriverKind, tempfile::TempDir,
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
      env: [(key.into(), value.into())].into(),
      exposure: Exposure::Direct,
      instructions: Instructions::Prompt,
      name: "foo".parse().unwrap(),
      program: "sh".into(),
    }
  }

  fn initialize(result: &str) -> Harness {
    fake("FAKE_AGENT_INITIALIZE", result)
  }

  #[tokio::test]
  async fn conformance() {
    let dir = TempDir::new().unwrap();

    mikage_provider::conformance(
      &Acp::default(),
      OpenSession {
        cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
        harness: initialize(
          r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}"#,
        ),
        log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
        mcp: None,
        resume: None,
      },
    )
    .await;
  }

  #[tokio::test]
  async fn connect() {
    let connection = Acp::default()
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
  async fn instructions() {
    async fn case(instructions: Instructions, expected: [&str; 2]) {
      let dir = TempDir::new().unwrap();

      let Opened {
        mut events,
        session,
        ..
      } = Acp::default()
        .open(OpenSession {
          cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
          harness: Harness {
            instructions,
            ..initialize(r#"{"protocolVersion":1}"#)
          },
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
        session
          .start_turn(TurnInput {
            attachments: Vec::new(),
            handoff: None,
            run: RunId::generate(),
            text: "echo".into(),
          })
          .unwrap();

        assert_eq!(
          events.recv().await.unwrap(),
          ProviderEvent::ItemDelta {
            event: AgentEvent::MessageChunk {
              text: expected.into(),
            },
          },
        );

        events.recv().await.unwrap();
      }
    }

    case(Instructions::Prompt, ["qux echo", "echo"]).await;
    case(Instructions::Server, ["echo", "echo"]).await;
  }

  #[tokio::test]
  async fn modes() {
    let dir = TempDir::new().unwrap();

    let option = |current: &str| ConfigOption {
      category: Some("mode".into()),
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
    } = Acp::default()
      .open(OpenSession {
        cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
        harness: fake(
          "FAKE_AGENT_MODES",
          r#"{"currentModeId":"foo","availableModes":[{"id":"foo","name":"Foo"},{"id":"baz","name":"Baz"}]}"#,
        ),
        log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
        mcp: None,
        resume: None,
      })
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
      .start_turn(TurnInput {
        attachments: Vec::new(),
        handoff: None,
        run: RunId::generate(),
        text: "mode foo".into(),
      })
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

    let error = Acp::default()
      .open(OpenSession {
        cwd: "/".into(),
        harness: fake("FAKE_AGENT_ERROR", r#"{"code":-32000,"message":"foo"}"#),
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
    assert_eq!(
      Acp::default()
        .probe(&initialize(
          r#"{"protocolVersion":1,"agentInfo":{"name":"foo","version":"1.2.3"},"authMethods":[{"id":"bar","name":"Bar","description":"baz"}]}"#,
        ))
        .await,
      Probe {
        auth: vec![AuthMethod {
          description: Some("baz".into()),
          id: "bar".into(),
          name: "Bar".into(),
        }],
        message: None,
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
        status: ProbeStatus::Ready,
        version: Some("1.2.3".into()),
      },
    );

    assert_eq!(
      Acp::default()
        .probe(&fake(
          "FAKE_AGENT_ERROR",
          r#"{"code":-32000,"message":"foo"}"#
        ))
        .await,
      Probe {
        auth: Vec::new(),
        message: None,
        options: Vec::new(),
        status: ProbeStatus::Unauthenticated,
        version: None,
      },
    );

    assert_eq!(
      Acp::default()
        .probe(&fake(
          "FAKE_AGENT_ERROR",
          r#"{"code":-32603,"message":"foo"}"#
        ))
        .await,
      Probe {
        auth: Vec::new(),
        message: Some("agent returned error for `session/new`: foo".into(),),
        options: Vec::new(),
        status: ProbeStatus::Error,
        version: None,
      },
    );

    assert_eq!(
      Acp::default()
        .probe(&Harness {
          program: "/foo".into(),
          ..initialize("{}")
        })
        .await,
      Probe {
        auth: Vec::new(),
        message: Some(
          "failed to spawn agent `/foo`: No such file or directory (os error 2)"
            .into(),
        ),
        options: Vec::new(),
        status: ProbeStatus::Error,
        version: None,
      },
    );
  }

  #[tokio::test]
  async fn open_error() {
    let dir = TempDir::new().unwrap();

    let error = Acp::default()
      .open(OpenSession {
        cwd: "/".into(),
        harness: initialize(r#"{"protocolVersion":0}"#),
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
}

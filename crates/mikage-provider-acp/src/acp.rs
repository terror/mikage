use super::*;

#[derive(Default)]
pub struct Acp;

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

  pub async fn connect(
    harness: &Harness,
    stderr: impl Into<Stdio>,
  ) -> Result<Connection> {
    let agent =
      Agent::spawn(&harness.program, &harness.args, &harness.env, stderr)?;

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

  async fn probe(harness: Harness) -> Probe {
    let error = match tokio::time::timeout(
      Self::PROBE_TIMEOUT,
      Self::connect(&harness, Stdio::null()),
    )
    .await
    {
      Ok(Ok(connection)) => {
        return Probe {
          auth: connection.auth,
          message: None,
          status: ProbeStatus::Ready,
          version: connection.version,
        };
      }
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
      status: ProbeStatus::Error,
      version: None,
    }
  }

  async fn start(request: OpenSession) -> Result<Opened> {
    let log = File::create(&request.log).context(error::LogCreate {
      path: request.log.clone(),
    })?;

    let Connection {
      mut agent,
      capabilities,
      ..
    } = Self::connect(&request.harness, log).await?;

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
        .map(|response| (resume, response.config_options)),
      _ => None,
    };

    agent.inbox.drain();

    let resumed = loaded.is_some();

    let (native, options) = if let Some(loaded) = loaded {
      loaded
    } else {
      let response = agent
        .client
        .request(v1::NewSessionRequest::new(request.cwd).mcp_servers(servers))
        .await?;

      (response.session_id.0.to_string(), response.config_options)
    };

    let (events, receiver) = mpsc::unbounded_channel();

    Ok(Opened {
      events: receiver,
      native: native.clone(),
      options: options.unwrap_or_default().normalize(),
      resumed,
      session: Box::new(AcpSession::spawn(
        agent,
        capabilities,
        events,
        v1::SessionId::new(native),
        instructions.filter(|_| {
          !resumed && request.harness.instructions == Instructions::Prompt
        }),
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

      match Self::start(request).await {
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
    Box::pin(Self::probe(harness.clone()))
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

  fn fake(result: &str) -> Harness {
    Harness {
      args: vec![
        "-c".into(),
        format!(
          r#"read line && echo '{{"jsonrpc":"2.0","id":0,"result":{result}}}' && cat"#
        ),
      ],
      driver: DriverKind::Acp,
      env: BTreeMap::new(),
      exposure: Exposure::Direct,
      instructions: Instructions::Prompt,
      name: "foo".parse().unwrap(),
      program: "sh".into(),
    }
  }

  #[tokio::test]
  async fn conformance() {
    let dir = TempDir::new().unwrap();

    let script = r#"
      reply() {
        printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$1" "$2"
      }

      option() {
        printf '[{"id":"foo","name":"bar","category":"model","type":"select","currentValue":"%s","options":[{"value":"foo","name":"Foo"},{"value":"baz","name":"Baz"}]}]' "$1"
      }

      chunk() {
        printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"foo","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"%s"}}}}\n' "$1"
      }

      while IFS= read -r line; do
        id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
        case "$line" in
          *'"method":"initialize"'*) reply "$id" '{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}' ;;
          *'"method":"session/new"'*) reply "$id" "{\"sessionId\":\"foo\",\"configOptions\":$(option foo)}" ;;
          *'"method":"session/set_config_option"'*) reply "$id" "{\"configOptions\":$(option baz)}" ;;
          *'"method":"session/load"'*) chunk bar; reply "$id" '{}' ;;
          *'"method":"session/prompt"'*)
            prompt=$id
            case "$line" in
              *'"text":"request"'*)
                echo '{"jsonrpc":"2.0","id":"bar","method":"session/request_permission","params":{"sessionId":"foo","toolCall":{"toolCallId":"baz","title":"qux"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}'
                ;;
              *'"text":"wait"'*) chunk wait ;;
              *) chunk foo; reply "$id" '{"stopReason":"end_turn"}' ;;
            esac
            ;;
          *'"method":"session/cancel"'*) reply "$prompt" '{"stopReason":"cancelled"}' ;;
          *'"optionId":"allow"'*) reply "$prompt" '{"stopReason":"end_turn"}' ;;
        esac
      done
    "#;

    mikage_provider::conformance(
      &Acp,
      OpenSession {
        cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
        harness: Harness {
          args: vec!["-c".into(), script.into()],
          driver: DriverKind::Acp,
          env: BTreeMap::new(),
          exposure: Exposure::Direct,
          instructions: Instructions::Prompt,
          name: "foo".parse().unwrap(),
          program: "sh".into(),
        },
        log: Utf8PathBuf::try_from(dir.path().join("log")).unwrap(),
        mcp: None,
        resume: None,
      },
    )
    .await;
  }

  #[tokio::test]
  async fn connect() {
    let connection = Acp::connect(
      &fake(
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

      let script = r#"
      while IFS= read -r line; do
        id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
        case "$line" in
          *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":1}}\n' "$id" ;;
          *'"method":"session/new"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"sessionId":"foo"}}\n' "$id" ;;
          *'"method":"session/prompt"'*)
            case "$line" in
              *'"text":"qux"'*) text=qux ;;
              *) text=none ;;
            esac
            printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"foo","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"%s"}}}}\n' "$text"
            printf '{"jsonrpc":"2.0","id":%s,"result":{"stopReason":"end_turn"}}\n' "$id"
            ;;
        esac
      done
    "#;

      let Opened {
        mut events,
        session,
        ..
      } = Acp
        .open(OpenSession {
          cwd: Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap(),
          harness: Harness {
            args: vec!["-c".into(), script.into()],
            instructions,
            ..fake("{}")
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
            handoff: None,
            run: RunId::generate(),
            text: "foo".into(),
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

    case(Instructions::Prompt, ["qux", "none"]).await;
    case(Instructions::Server, ["none", "none"]).await;
  }

  #[tokio::test]
  async fn open_unauthenticated() {
    let dir = TempDir::new().unwrap();

    let error = Acp
      .open(OpenSession {
        cwd: "/".into(),
        harness: Harness {
          args: vec![
            "-c".into(),
            r#"
              read line
              echo '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}'
              read line
              echo '{"jsonrpc":"2.0","id":1,"error":{"code":-32000,"message":"foo"}}'
              cat
            "#
            .into(),
          ],
          driver: DriverKind::Acp,
          env: BTreeMap::new(),
          exposure: Exposure::Direct,
          instructions: Instructions::Prompt,
          name: "foo".parse().unwrap(),
          program: "sh".into(),
        },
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
      Acp
        .probe(&fake(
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
        status: ProbeStatus::Ready,
        version: Some("1.2.3".into()),
      },
    );

    assert_eq!(
      Acp
        .probe(&Harness {
          program: "/foo".into(),
          ..fake("{}")
        })
        .await,
      Probe {
        auth: Vec::new(),
        message: Some(
          "failed to spawn agent `/foo`: No such file or directory (os error 2)"
            .into(),
        ),
        status: ProbeStatus::Error,
        version: None,
      },
    );
  }

  #[tokio::test]
  async fn open_error() {
    let dir = TempDir::new().unwrap();

    let error = Acp
      .open(OpenSession {
        cwd: "/".into(),
        harness: fake(r#"{"protocolVersion":0}"#),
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

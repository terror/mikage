use {
  super::*,
  update::{commands, compaction, done, edit, read, reconnecting, say, used},
};

pub(crate) struct Agent {
  asked: i64,
  asks: BTreeSet<RequestId>,
  compaction: bool,
  current: String,
  cwd: Utf8PathBuf,
  mcp: Option<McpServerHttp>,
  model: String,
  notices: bool,
  on_cancel: OnCancel,
  prompt: Option<RequestId>,
  servers: Vec<McpServer>,
  session: SessionId,
  settings: Settings,
  tools: Tools,
  wake: Option<Wake>,
  writer: Writer,
}

impl Agent {
  async fn answer(&mut self, envelope: Envelope) -> Result {
    let asked = envelope.id.is_some_and(|id| self.asks.remove(&id));

    ensure!(asked, error::UnexpectedResponse);

    let result = envelope.result.unwrap_or_default();

    let response = RequestPermissionResponse::deserialize(result)?;

    if !self.asks.is_empty() {
      return Ok(());
    }

    let reason = match response.outcome {
      RequestPermissionOutcome::Selected(outcome)
        if *outcome.option_id.0 == *"allow" =>
      {
        StopReason::EndTurn
      }
      RequestPermissionOutcome::Selected(_) => StopReason::Refusal,
      _ => StopReason::Cancelled,
    };

    self.finish(reason).await
  }

  async fn ask(&mut self) -> Result {
    self.asked += 1;

    let id = RequestId::Number(self.asked);

    self.asks.insert(id.clone());

    let call = ToolCallUpdateFields::new()
      .title("bar")
      .kind(ToolKind::Execute)
      .raw_input(json!({"command": "bar"}));

    let options = [
      ("allow", "Allow", PermissionOptionKind::AllowOnce),
      ("reject", "Reject", PermissionOptionKind::RejectOnce),
    ]
    .map(|(id, name, kind)| PermissionOption::new(id, name, kind));

    let request = Request {
      id,
      method: CLIENT_METHOD_NAMES.session_request_permission.into(),
      params: Some(RequestPermissionRequest::new(
        self.session.clone(),
        ToolCallUpdate::new("foo", call),
        options.into(),
      )),
    };

    Ok(self.writer.send(request).await?)
  }

  async fn cancel(&mut self) -> Result {
    match self.on_cancel {
      OnCancel::Ask => {
        self.on_cancel = OnCancel::Finish;
        self.ask().await
      }
      OnCancel::Fail => {
        self
          .reply(Err::<(), _>(v1::Error::new(-32603, "foo")))
          .await
      }
      OnCancel::Finish if self.wake == Some(Wake::Hold) => {
        self.settle(say("stopped")).await
      }
      OnCancel::Finish => self.finish(StopReason::Cancelled).await,
      OnCancel::Ignore => Ok(()),
    }
  }

  fn configure(
    &mut self,
    request: &SetSessionConfigOptionRequest,
  ) -> Result<SetSessionConfigOptionResponse, v1::Error> {
    let value = request.value.as_value_id().map(ToString::to_string);

    let value = value.ok_or_else(v1::Error::invalid_params)?;

    if *request.config_id.0 == *"qux" {
      self.model = value;
    } else if self.settings.reject.as_ref() == Some(&value)
      && self.model != value
    {
      return Err(v1::Error::new(-32602, "foo"));
    } else {
      self.current = value;
    }

    Ok(SetSessionConfigOptionResponse::new(self.options()))
  }

  async fn finish(&mut self, reason: StopReason) -> Result {
    self.reply(Ok(PromptResponse::new(reason))).await
  }

  async fn hang(path: Utf8PathBuf) -> Result {
    let mut file = File::options().write(true).open(path)?;

    let mut child = Command::new("sleep")
      .arg("60")
      .stdout(file.try_clone()?)
      .spawn()?;

    writeln!(file, "hang")?;

    child.wait().await?;

    Ok(())
  }

  fn initialize(&self) -> InitializeResponse {
    let capabilities = AgentCapabilities::new()
      .mcp_capabilities(McpCapabilities::new().http(true))
      .meta(Extra::ClaudeCode {
        parent_tool_use_id: None,
      });

    let response = InitializeResponse::new(ProtocolVersion::V1);

    if self.settings.auth.is_none() {
      return response.agent_capabilities(capabilities);
    }

    let auth =
      AgentAuthCapabilities::new().status(AuthStatusCapabilities::new());

    let agent = AuthMethodAgent::new("foo", "Foo").description("bar");

    let terminal =
      AuthMethodTerminal::new("baz", "Baz").args(vec!["login".into()]);

    response
      .agent_capabilities(capabilities.auth(auth))
      .auth_methods(vec![
        AuthMethod::Agent(agent),
        AuthMethod::Terminal(terminal),
      ])
  }

  pub(crate) fn new(
    settings: Settings,
    stdout: impl AsyncWrite + Send + 'static,
    tools: Tools,
  ) -> Self {
    Self {
      asked: 0,
      asks: BTreeSet::new(),
      compaction: false,
      current: "foo".into(),
      cwd: Utf8PathBuf::new(),
      mcp: None,
      model: "foo".into(),
      notices: false,
      on_cancel: OnCancel::Finish,
      prompt: None,
      servers: Vec::new(),
      session: SessionId::new(format!("foo-{}", RunId::generate())),
      settings,
      tools,
      wake: None,
      writer: Writer::new(stdout),
    }
  }

  async fn notice(&self, message: RawNotice) -> Result {
    if !self.notices {
      return Ok(());
    }

    let session_id = self.session.clone();

    let params = RawMessage {
      message,
      session_id,
    };

    self.notify("_claude/sdkMessage", params).await
  }

  async fn notify(&self, method: &str, params: impl Serialize) -> Result {
    let notification = Notification {
      method: method.into(),
      params: Some(params),
    };

    Ok(self.writer.send(notification).await?)
  }

  fn open(
    &mut self,
    request: NewSessionRequest,
  ) -> Result<NewSessionResponse, v1::Error> {
    if let Some(error) = &self.settings.error {
      return Err(error.clone());
    }

    if !self.settings.signed_in() {
      return Err(v1::Error::auth_required());
    }

    self.cwd = Utf8PathBuf::try_from(request.cwd)
      .map_err(|_| v1::Error::invalid_params())?;

    let (mikage, servers) = request
      .mcp_servers
      .into_iter()
      .partition::<Vec<McpServer>, _>(|server| match server {
        McpServer::Http(server) => server.name == Acp::MCP,
        McpServer::Stdio(server) => server.name == Acp::MCP,
        _ => false,
      });

    self.mcp = mikage.into_iter().find_map(|server| match server {
      McpServer::Http(server) => Some(server),
      _ => None,
    });

    self.servers = servers;

    self.notices = request
      .meta
      .as_ref()
      .and_then(|meta| meta.get("claudeCode")?.get("emitRawSDKMessages"))
      .is_some();

    let response = NewSessionResponse::new(self.session.clone());

    Ok(match &self.settings.modes {
      Some(modes) => response.modes(modes.clone()),
      None => response.config_options(self.options()),
    })
  }

  fn options(&self) -> Vec<SessionConfigOption> {
    let option = |id: &'static str, name: &str, current: &str| {
      let values = [("foo", "Foo"), ("baz", "Baz")]
        .map(|(value, name)| SessionConfigSelectOption::new(value, name));

      SessionConfigOption::select(id, name, current.to_owned(), values.to_vec())
    };

    let model = self.settings.reject.as_ref().map(|_| {
      option("qux", "qux", &self.model)
        .category(SessionConfigOptionCategory::Model)
    });

    let option = option("foo", "bar", &self.current)
      .category(self.settings.category.clone());

    model.into_iter().chain([option]).collect()
  }

  async fn play(
    &mut self,
    scenario: Scenario,
    text: &str,
    prompt: &[ContentBlock],
  ) -> Result {
    let updates = match scenario {
      Scenario::Ask(more) => {
        self.send([say("ask")]).await?;
        self.ask().await?;

        if let Some(more) = more {
          self.ask().await?;
          self.send([say(more)]).await?;
        }

        return Ok(());
      }
      Scenario::Commands => vec![commands()],
      Scenario::Compact if !self.compaction => Vec::new(),
      Scenario::Compact => {
        self
          .send([used(None, None), compaction(CompactionStatus::InProgress)])
          .await?;

        let compact_metadata =
          json!({"post_tokens": 8000, "pre_tokens": 53000});

        self
          .notice(RawNotice::CompactBoundary { compact_metadata })
          .await?;

        vec![
          compaction(CompactionStatus::Completed),
          SessionUpdate::UsageUpdate(UsageUpdate::new(8_000, 200_000)),
          say("bar"),
        ]
      }
      Scenario::Config => {
        self.current = "foo".into();

        let update = ConfigOptionUpdate::new(self.options());

        vec![SessionUpdate::ConfigOptionUpdate(update)]
      }
      Scenario::Crash => {
        self.send([say("bar")]).await?;
        return error::Crashed.fail();
      }
      Scenario::Echo => {
        vec![say(Self::texts(prompt).collect::<Vec<&str>>().join(" "))]
      }
      Scenario::Exhaust => {
        self.notice(RawNotice::RETRY).await?;
        self.send([say("bar")]).await?;

        return self
          .reply(Err::<(), _>(v1::Error::new(-32603, "foo")))
          .await;
      }
      Scenario::Expire => {
        self.ask().await?;
        Vec::new()
      }
      Scenario::Fail => {
        return self
          .reply(Err::<(), _>(v1::Error::new(-32603, "foo")))
          .await;
      }
      Scenario::Flood(count) => vec![say("bar"); count],
      Scenario::Limit(resets) => {
        let data = v1::QuotaExceededErrorData::new().resets_at(resets);

        return self
          .reply(Err::<(), _>(
            v1::Error::new(-32003, "foo").data(serde_json::to_value(data)?),
          ))
          .await;
      }
      Scenario::Hang(path) => {
        Self::hang(path).await?;
        Vec::new()
      }
      Scenario::Hold(on_cancel) => {
        self.on_cancel = on_cancel;
        return self.send([say(text)]).await;
      }
      Scenario::Link => {
        let links = prompt.iter().filter_map(|block| match block {
          ContentBlock::ResourceLink(link) => Some(link.uri.as_str()),
          _ => None,
        });

        vec![say(links.collect::<Vec<&str>>().join(" "))]
      }
      Scenario::Mcp(tool) => {
        let missing = "MCP server";

        let server = self.mcp.clone().context(error::Missing { missing })?;

        let text = (self.tools)(server, tool.clone())
          .await
          .context(error::Mcp { tool })?;

        vec![say(text)]
      }
      Scenario::Mode(mode) => {
        vec![SessionUpdate::CurrentModeUpdate(CurrentModeUpdate::new(
          mode,
        ))]
      }
      Scenario::Option => vec![say(&self.current)],
      Scenario::Quota => {
        for used in [1.0, 1.0, 2.0] {
          self.quota(used).await?;
        }

        vec![say("bar")]
      }
      Scenario::Reconnect => vec![
        reconnecting("Reconnecting... 2/5", Some("foo")),
        reconnecting("Waiting", None),
        say("bar"),
      ],
      Scenario::Reply => vec![say("bar")],
      Scenario::Retry => {
        self.notice(RawNotice::RETRY).await?;

        vec![say("bar"), say("baz")]
      }
      Scenario::Servers => vec![say(serde_json::to_string(&self.servers)?)],
      Scenario::Steps => vec![
        read("foo", None),
        read("bar", None),
        read("baz", None),
        say("foo"),
        read("qux", None),
      ],
      Scenario::Tool => vec![edit(&self.write()?), done("foo")],
      Scenario::Usage(cost) => {
        self
          .send([used(None, None), used(cost, None), say("bar")])
          .await?;

        return self.reply(Ok(Answered::foo())).await;
      }
      Scenario::Wake(wake) => {
        self.wake = Some(wake);
        self.send([say("bar")]).await?;

        let tasks = vec![
          RawTask::new("foo", "baz", Some(1)),
          RawTask::new("bar", "bar", None),
        ];

        self
          .notice(RawNotice::BackgroundTasksChanged { tasks })
          .await?;

        Vec::new()
      }
    };

    self.send(updates).await?;

    self.finish(StopReason::EndTurn).await
  }

  async fn prompt(&mut self, prompt: &[ContentBlock]) -> Result {
    self.on_cancel = OnCancel::Finish;

    let text = Self::texts(prompt).last().unwrap_or_default();

    match text.parse::<Scenario>() {
      Ok(scenario) => self.play(scenario, text, prompt).await,
      Err(error) => {
        let error = v1::Error::new(-32603, error.to_string());
        self.reply(Err::<(), _>(error)).await
      }
    }
  }

  async fn quota(&self, used: f64) -> Result {
    let meter = QuotaMeter::new("bar")
      .label("Bar")
      .resets_at("2026-12-25T19:00:00.000Z")
      .used_percent(used)
      .window("PT5H");

    let pool = QuotaPool::new("foo", vec![meter]).label("Foo");

    let params = QuotaStatusUpdateNotification::new(vec![pool]);

    self
      .notify(CLIENT_METHOD_NAMES.quota_status_update, params)
      .await
  }

  async fn reply(
    &mut self,
    response: Result<impl Serialize, v1::Error>,
  ) -> Result {
    match self.prompt.take() {
      Some(id) => self.respond(id, response).await,
      None => Ok(()),
    }
  }

  async fn request(&mut self, id: RequestId, request: ClientRequest) -> Result {
    let response = match request {
      ClientRequest::AuthStatusRequest(_) => Ok(json!(self.settings.status())),
      ClientRequest::AuthenticateRequest(_) => match self.settings.sign_in() {
        Ok(()) => Ok(json!(AuthenticateResponse::new())),
        Err(_) => Err(v1::Error::new(-32000, "foo")),
      },
      ClientRequest::InitializeRequest(request) => {
        self.compaction = request
          .client_capabilities
          .session
          .is_some_and(|session| session.compaction.is_some());

        Ok(json!(match &self.settings.initialize {
          Some(response) => response.clone(),
          None => self.initialize(),
        }))
      }
      ClientRequest::LoadSessionRequest(request) => {
        self.session = request.session_id;
        self.send([say("history"), commands()]).await?;

        let response = LoadSessionResponse::new();

        Ok(json!(response.config_options(self.options())))
      }
      ClientRequest::NewSessionRequest(request) => {
        self.open(request).map(|response| json!(response))
      }
      ClientRequest::PromptRequest(request) => {
        self.prompt = Some(id);
        return self.prompt(&request.prompt).await;
      }
      ClientRequest::SetSessionConfigOptionRequest(request) => {
        let value = request.value.as_value_id().map(ToString::to_string);

        if value.is_some() && value == self.settings.ignore {
          return Ok(());
        }

        let response = self.configure(&request);
        self.respond(id, response).await?;
        return self.work().await;
      }
      ClientRequest::SetSessionModeRequest(_) => {
        Ok(json!(SetSessionModeResponse::new()))
      }
      _ => Err(v1::Error::method_not_found()),
    };

    self.respond(id, response).await
  }

  async fn respond(
    &self,
    id: RequestId,
    response: Result<impl Serialize, v1::Error>,
  ) -> Result {
    Ok(self.writer.send(Response::new(id, response)).await?)
  }

  pub(crate) async fn run(
    mut self,
    stdin: impl AsyncRead + Unpin,
    stderr: &mut (impl AsyncWrite + Unpin),
  ) -> Result {
    let mut lines = BufReader::new(stdin).lines();

    while let Some(line) = lines.next_line().await? {
      let envelope = serde_json::from_str::<Envelope>(&line)?;

      let log = envelope.method.as_deref().unwrap_or("response");

      stderr.write_all(format!("{log}\n").as_bytes()).await?;

      stderr.flush().await?;

      match envelope {
        Envelope {
          id: Some(id),
          method: Some(method),
          params,
          ..
        } => match ClientRequest::from_method_and_params(&method, &params) {
          Ok(request) => self.request(id, request).await?,
          Err(error) => {
            let error = match error {
              MethodDispatchError::UnknownMethod { .. } => {
                v1::Error::method_not_found()
              }
              _ => v1::Error::invalid_params(),
            };

            self.respond(id, Err::<(), _>(error)).await?;
          }
        },
        Envelope {
          method: Some(method),
          ..
        } => {
          let known = method == AGENT_METHOD_NAMES.session_cancel;

          ensure!(known, error::UnknownNotification { method });

          self.cancel().await?;
        }
        envelope => self.answer(envelope).await?,
      }
    }

    Ok(())
  }

  async fn send(
    &self,
    updates: impl IntoIterator<Item = SessionUpdate>,
  ) -> Result {
    for update in updates {
      let params = SessionNotification::new(self.session.clone(), update);

      self
        .notify(CLIENT_METHOD_NAMES.session_update, params)
        .await?;
    }

    Ok(())
  }

  async fn settle(&mut self, last: SessionUpdate) -> Result {
    self.wake = None;

    self
      .send([last, used(Some(0.5), Some(Extra::Model("foo")))])
      .await
  }

  fn texts(prompt: &[ContentBlock]) -> impl Iterator<Item = &str> {
    prompt.iter().filter_map(|block| match block {
      ContentBlock::Text(text) => Some(text.text.as_str()),
      _ => None,
    })
  }

  async fn work(&mut self) -> Result {
    let Some(wake) = self.wake else {
      return Ok(());
    };

    let nested = Extra::ClaudeCode {
      parent_tool_use_id: Some("bar"),
    };

    self
      .send([done("bar"), say("notice"), read("baz", Some(nested))])
      .await?;

    for notice in [
      RawNotice::TaskNotification { summary: "baz" },
      RawNotice::BackgroundTasksChanged { tasks: Vec::new() },
    ] {
      self.notice(notice).await?;
    }

    self.write()?;

    self.send([read("foo", None)]).await?;

    if wake != Wake::Once {
      return Ok(());
    }

    let woken = ContentChunk::new("woken".into()).message_id("foo");

    self.settle(SessionUpdate::AgentMessageChunk(woken)).await
  }

  fn write(&self) -> Result<Utf8PathBuf> {
    let path = self.cwd.join("foo");

    fs::write(&path, "bar\n")?;

    Ok(path)
  }
}

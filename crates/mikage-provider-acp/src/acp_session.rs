use super::*;

pub(crate) struct AcpSession {
  acp: v1::SessionId,
  capabilities: Capabilities,
  client: Client,
  modes: Modes,
  requests: Requests<Permission>,
  worker: Worker,
}

impl AcpSession {
  pub(crate) fn block(content: Content) -> v1::ContentBlock {
    match content {
      Content::File(attachment) => {
        v1::ContentBlock::ResourceLink(v1::ResourceLink::new(
          attachment.name(),
          format!("file://{}", attachment.path()),
        ))
      }
      Content::Image { data, mime } => {
        v1::ContentBlock::Image(v1::ImageContent::new(data, mime))
      }
    }
  }

  pub(crate) fn blocks(
    texts: impl IntoIterator<Item = String>,
    attachments: Vec<Content>,
  ) -> Vec<v1::ContentBlock> {
    texts
      .into_iter()
      .filter(|text| !text.trim().is_empty())
      .map(|text| v1::ContentBlock::Text(v1::TextContent::new(text)))
      .chain(attachments.into_iter().map(Self::block))
      .collect()
  }

  pub(crate) fn spawn(
    agent: Agent,
    capabilities: Capabilities,
    turns: Turns<Permission>,
    Resume { cost, native }: Resume,
    modes: Option<v1::SessionModeState>,
    preamble: Vec<String>,
    unprompted: bool,
  ) -> Self {
    let acp = v1::SessionId::new(native);

    let requests = turns.requests();

    let modes = Arc::new(Mutex::new(modes));

    let client = agent.client.clone();

    let images = capabilities.contains(Capability::ImagePrompts);

    let worker = Worker::spawn(|controls| {
      Pump {
        acp: acp.clone(),
        agent,
        backoff: Backoff::Idle,
        billed: cost,
        context: None,
        controls,
        cost: None,
        images,
        modes: modes.clone(),
        preamble,
        reduction: None,
        turns,
        unprompted,
        work: Work::default(),
      }
      .run()
    });

    Self {
      acp,
      capabilities,
      client,
      modes,
      requests,
      worker,
    }
  }
}

impl Session for AcpSession {
  fn capabilities(&self) -> &Capabilities {
    &self.capabilities
  }

  fn close(&self) -> BoxFuture<'_, ()> {
    Box::pin(self.worker.close())
  }

  fn configure(
    &self,
    option: String,
    value: String,
  ) -> BoxFuture<'_, mikage_provider::Result<Vec<ConfigOption>>> {
    Box::pin(async move {
      let modes = self.modes.lock().unwrap().clone();

      if let Some(mut modes) = modes {
        self
          .client
          .request(v1::SetSessionModeRequest::new(
            self.acp.clone(),
            value.clone(),
          ))
          .await
          .boxed()
          .context(mikage_provider::error::Configure {
            option: option.clone(),
            value: value.clone(),
          })?;

        modes.current_mode_id = v1::SessionModeId::new(value);

        *self.modes.lock().unwrap() = Some(modes.clone());

        return Ok(vec![modes.normalize()]);
      }

      let response = self
        .client
        .request(v1::SetSessionConfigOptionRequest::new(
          self.acp.clone(),
          option.clone(),
          value.as_str(),
        ))
        .await
        .boxed()
        .context(mikage_provider::error::Configure {
          option: option.clone(),
          value: value.clone(),
        })?;

      Ok(response.config_options.normalize())
    })
  }

  fn interrupt(&self, run: RunId) -> mikage_provider::Result {
    self.worker.interrupt(run)
  }

  fn respond(
    &self,
    request: ApprovalId,
    response: ApprovalResponse,
  ) -> BoxFuture<'_, mikage_provider::Result> {
    Box::pin(async move {
      let permission = self.requests.take(request)?;

      let outcome = match response {
        ApprovalResponse::Answered { .. } | ApprovalResponse::Declined => {
          v1::RequestPermissionOutcome::Cancelled
        }
        ApprovalResponse::Selected { option } => {
          v1::RequestPermissionOutcome::Selected(
            v1::SelectedPermissionOutcome::new(option),
          )
        }
      };

      permission
        .respond(outcome)
        .await
        .boxed()
        .context(mikage_provider::error::Respond { request })
    })
  }

  fn start_turn(&self, turn: TurnInput) -> mikage_provider::Result {
    self.worker.start_turn(turn)
  }

  fn steer(&self, _run: RunId, _turn: TurnInput) -> mikage_provider::Result {
    mikage_provider::error::SteerUnsupported.fail()
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream},
  };

  fn connect() -> (
    AcpSession,
    mpsc::UnboundedReceiver<ProviderEvent>,
    BufReader<DuplexStream>,
  ) {
    let mut agent = Agent::spawn(
      &Spawner::default(),
      "sleep",
      &["60".into()],
      &BTreeMap::new(),
      Stderr::Null,
    )
    .unwrap();

    let (client, peer) = tokio::io::duplex(1024);

    let (reader, writer) = tokio::io::split(client);

    (agent.client, agent.inbox) = Client::connect(reader, writer);

    let (turns, receiver) = Turns::new();

    let session = AcpSession::spawn(
      agent,
      Capabilities::default(),
      turns,
      Resume {
        cost: None,
        native: "foo".into(),
      },
      None,
      Vec::new(),
      false,
    );

    (session, receiver, BufReader::new(peer))
  }

  #[tokio::test]
  async fn answer_then_exit() {
    let (session, mut receiver, mut peer) = connect();

    let run = RunId::generate();

    session.start_turn(TurnInput::new(run, "bar")).unwrap();

    peer.read_line(&mut String::new()).await.unwrap();

    peer
      .get_mut()
      .write_all(
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"stopReason\":\"end_turn\"}}\n",
      )
      .await
      .unwrap();

    drop(peer);

    assert_eq!(
      receiver.recv().await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::Completed {
          stop_reason: StopReason::EndTurn,
        },
        run,
      },
    );
  }

  #[tokio::test]
  async fn answer_with_open_request() {
    let (session, mut receiver, mut peer) = connect();

    let run = RunId::generate();

    session.start_turn(TurnInput::new(run, "bar")).unwrap();

    peer.read_line(&mut String::new()).await.unwrap();

    peer
      .get_mut()
      .write_all(
        concat!(
          r#"{"jsonrpc":"2.0","id":"baz","method":"session/request_permission","params":{"sessionId":"foo","toolCall":{"toolCallId":"foo"},"options":[]}}"#,
          "\n",
          r#"{"jsonrpc":"2.0","id":0,"result":{"stopReason":"end_turn"}}"#,
          "\n",
        )
        .as_bytes(),
      )
      .await
      .unwrap();

    receiver.recv().await.unwrap();

    assert_eq!(
      receiver.recv().await.unwrap(),
      ProviderEvent::TurnEnded {
        outcome: TurnOutcome::ended(),
        run,
      },
    );

    let mut line = String::new();

    peer.read_line(&mut line).await.unwrap();

    assert_eq!(
      serde_json::from_str::<Value>(&line).unwrap(),
      json!({
        "id": "baz",
        "jsonrpc": "2.0",
        "result": {"outcome": {"outcome": "cancelled"}},
      }),
    );

    peer
      .get_mut()
      .write_all(
        concat!(
          r#"{"jsonrpc":"2.0","id":"qux","method":"session/request_permission","params":{"sessionId":"foo","toolCall":{"toolCallId":"foo"},"options":[]}}"#,
          "\n",
        )
        .as_bytes(),
      )
      .await
      .unwrap();

    line.clear();

    peer.read_line(&mut line).await.unwrap();

    assert_eq!(
      serde_json::from_str::<Value>(&line).unwrap(),
      json!({
        "id": "qux",
        "jsonrpc": "2.0",
        "result": {"outcome": {"outcome": "cancelled"}},
      }),
    );
  }

  #[test]
  fn blocks() {
    assert_eq!(
      serde_json::to_value(AcpSession::blocks(
        ["foo".into(), String::new()],
        vec![Content::File("/bar".parse().unwrap())],
      ))
      .unwrap(),
      json!([
        {"type": "text", "text": "foo"},
        {"type": "resource_link", "name": "bar", "uri": "file:///bar"},
      ]),
    );
  }

  #[test]
  fn block() {
    #[track_caller]
    fn case(content: Content, expected: &Value) {
      assert_eq!(
        &serde_json::to_value(AcpSession::block(content)).unwrap(),
        expected,
      );
    }

    case(
      Content::File("/foo/bar.rs".parse().unwrap()),
      &json!({"type": "resource_link", "name": "bar.rs", "uri": "file:///foo/bar.rs"}),
    );

    case(
      Content::Image {
        data: "foo".into(),
        mime: "image/png",
      },
      &json!({"type": "image", "data": "foo", "mimeType": "image/png"}),
    );
  }
}

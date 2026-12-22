use super::*;

#[derive(Clone)]
pub struct Client {
  next_id: Arc<AtomicI64>,
  pending: Pending,
  writer: Writer,
}

impl Client {
  pub fn connect(
    reader: impl AsyncRead + Send + Unpin + 'static,
    writer: impl AsyncWrite + Send + 'static,
  ) -> (Self, Inbox) {
    let (sender, receiver) = mpsc::unbounded_channel();

    let client = Self {
      next_id: Arc::new(AtomicI64::new(0)),
      pending: Pending::new(),
      writer: Writer::new(writer),
    };

    tokio::spawn(client.clone().read(reader, sender));

    (client, Inbox::new(receiver))
  }

  async fn damaged(&self, line: &[u8]) {
    let Ok(Damaged {
      id: Some(id),
      method,
    }) = serde_json::from_slice(line)
    else {
      return;
    };

    match (method, id) {
      (Some(_), id) => {
        self
          .writer
          .send(Response::<(), _>::new(id, Err(v1::Error::parse_error())))
          .await
          .ok();
      }
      (None, RequestId::Number(id)) => self.pending.complete(
        id,
        Response::new(RequestId::Number(id), Err(v1::Error::parse_error())),
      ),
      (None, _) => {}
    }
  }

  async fn dispatch(
    &self,
    envelope: Envelope,
    inbox: &mpsc::UnboundedSender<Incoming>,
  ) {
    match envelope {
      Envelope {
        id: Some(id),
        method: Some(method),
        params,
        ..
      } => {
        let result = if method == CLIENT_METHOD_NAMES.session_request_permission
        {
          serde_json::from_value(params)
            .map(|request| {
              inbox
                .send(Incoming::Permission(Permission::new(
                  id.clone(),
                  request,
                  self.writer.clone(),
                )))
                .ok();
            })
            .map_err(|_| v1::Error::invalid_params())
        } else {
          Err(v1::Error::method_not_found())
        };

        if let Err(error) = result {
          self
            .writer
            .send(Response::<(), _>::new(id, Err(error)))
            .await
            .ok();
        }
      }
      Envelope {
        id: None,
        method: Some(method),
        params,
        ..
      } => {
        let incoming = if method == CLIENT_METHOD_NAMES.session_update {
          serde_json::from_value(params).ok().map(Incoming::Update)
        } else if method == CLIENT_METHOD_NAMES.quota_status_update {
          serde_json::from_value(params).ok().map(Incoming::Quota)
        } else if method == Notice::METHOD {
          Notice::summary(&params).map(Incoming::Notice)
        } else {
          None
        };

        if let Some(incoming) = incoming {
          inbox.send(incoming).ok();
        }
      }
      Envelope {
        error,
        id: Some(RequestId::Number(id)),
        method: None,
        result,
        ..
      } => {
        self.pending.complete(
          id,
          Response::new(id, error.map_or(Ok(result.unwrap_or_default()), Err)),
        );
      }
      Envelope { .. } => {}
    }
  }

  pub async fn notify<N: Notification>(&self, params: N) -> Result {
    self
      .writer
      .send(v1::Notification {
        method: N::NAME.into(),
        params: Some(params),
      })
      .await
  }

  async fn read(
    self,
    reader: impl AsyncRead + Unpin,
    inbox: mpsc::UnboundedSender<Incoming>,
  ) {
    let mut reader = BufReader::new(reader);

    let mut line = Vec::new();

    loop {
      line.clear();

      match reader.read_until(b'\n', &mut line).await {
        Ok(0) | Err(_) => break,
        Ok(_) => {}
      }

      match serde_json::from_slice::<Envelope>(&line) {
        Ok(envelope) => self.dispatch(envelope, &inbox).await,
        Err(error) => {
          eprintln!("error: failed to read line from agent: {error}");

          self.damaged(&line).await;
        }
      }
    }

    self.pending.close();
  }

  pub async fn request<M: Method>(&self, params: M) -> Result<M::Response> {
    let id = self.next_id.fetch_add(1, Ordering::Relaxed);

    let receiver = self
      .pending
      .register(id)
      .context(error::ConnectionClosed { method: M::NAME })?;

    let request = Request {
      id: RequestId::Number(id),
      method: M::NAME.into(),
      params: Some(params),
    };

    if let Err(error) = self.writer.send(request).await {
      self.pending.remove(id);
      return Err(error);
    }

    match receiver
      .await
      .ok()
      .context(error::ConnectionClosed { method: M::NAME })?
    {
      Response::Result { result, .. } => serde_json::from_value(result)
        .context(error::ResponseDeserialize { method: M::NAME }),
      Response::Error { error, .. } => {
        Err(error).context(error::Remote { method: M::NAME })
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    tokio::io::{DuplexStream, Lines, ReadHalf, WriteHalf},
  };

  struct Peer {
    lines: Lines<BufReader<ReadHalf<DuplexStream>>>,
    writer: WriteHalf<DuplexStream>,
  }

  impl Peer {
    fn connect() -> (Client, Inbox, Self) {
      let (client, peer) = tokio::io::duplex(1024);

      let (reader, writer) = tokio::io::split(client);

      let (client, inbox) = Client::connect(reader, writer);

      let (reader, writer) = tokio::io::split(peer);

      (
        client,
        inbox,
        Self {
          lines: BufReader::new(reader).lines(),
          writer,
        },
      )
    }

    async fn recv(&mut self) -> Value {
      serde_json::from_str(&self.lines.next_line().await.unwrap().unwrap())
        .unwrap()
    }

    async fn send(&mut self, value: Value) {
      let mut line = value.to_string();
      line.push('\n');
      self.writer.write_all(line.as_bytes()).await.unwrap();
    }
  }

  fn initialize(
    client: &Client,
  ) -> tokio::task::JoinHandle<Result<v1::InitializeResponse>> {
    let client = client.clone();
    tokio::spawn(async move {
      client
        .request(v1::InitializeRequest::new(ProtocolVersion::V1))
        .await
    })
  }

  #[tokio::test]
  async fn bad_line() {
    let (client, _inbox, mut peer) = Peer::connect();

    let response = initialize(&client);

    peer.recv().await;

    peer
      .writer
      .write_all(b"\xff\n{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":\"\xff\"}\n")
      .await
      .unwrap();

    let error = response.await.unwrap().unwrap_err();

    assert_eq!(
      ErrorChain(&error).to_string(),
      "agent returned error for `initialize`: Parse error",
    );
  }

  #[tokio::test]
  async fn closed() {
    let (client, _inbox, peer) = Peer::connect();

    drop(peer);

    assert_eq!(
      initialize(&client).await.unwrap().unwrap_err().to_string(),
      "connection closed before `initialize` response",
    );
  }

  #[tokio::test]
  async fn notification() {
    let (client, _inbox, mut peer) = Peer::connect();

    client
      .notify(v1::CancelNotification::new("foo"))
      .await
      .unwrap();

    assert_eq!(
      peer.recv().await,
      json!({"jsonrpc": "2.0", "method": "session/cancel", "params": {"sessionId": "foo"}}),
    );
  }

  #[tokio::test]
  async fn permission() {
    let (_client, mut inbox, mut peer) = Peer::connect();

    peer
      .send(json!({
        "jsonrpc": "2.0",
        "id": "foo",
        "method": "session/request_permission",
        "params": {
          "sessionId": "bar",
          "toolCall": {"toolCallId": "baz"},
          "options": [],
        },
      }))
      .await;

    let Some(Incoming::Permission(permission)) = inbox.recv().await else {
      panic!("expected permission request");
    };

    permission
      .respond(v1::RequestPermissionOutcome::Cancelled)
      .await
      .unwrap();

    assert_eq!(
      peer.recv().await,
      json!({"jsonrpc": "2.0", "id": "foo", "result": {"outcome": {"outcome": "cancelled"}}}),
    );
  }

  #[tokio::test]
  async fn request() {
    let (client, _inbox, mut peer) = Peer::connect();

    let response = initialize(&client);

    assert_eq!(
      peer.recv().await,
      json!({
        "jsonrpc": "2.0",
        "id": 0,
        "method": "initialize",
        "params": {
          "protocolVersion": 1,
          "clientCapabilities": {
            "fs": {"readTextFile": false, "writeTextFile": false},
            "terminal": false,
            "auth": {"terminal": false},
          },
        },
      }),
    );

    peer
      .send(
        json!({"jsonrpc": "2.0", "id": 0, "result": {"protocolVersion": 1}}),
      )
      .await;

    assert_eq!(
      response.await.unwrap().unwrap(),
      v1::InitializeResponse::new(ProtocolVersion::V1),
    );
  }

  #[tokio::test]
  async fn unknown_request() {
    let (_client, _inbox, mut peer) = Peer::connect();

    peer
      .send(json!({"jsonrpc": "2.0", "id": 0, "method": "foo"}))
      .await;

    assert_eq!(
      peer.recv().await,
      json!({"jsonrpc": "2.0", "id": 0, "error": {"code": -32601, "message": "Method not found"}}),
    );
  }

  #[tokio::test]
  async fn update() {
    let (_client, mut inbox, mut peer) = Peer::connect();

    peer
      .send(json!({
        "jsonrpc": "2.0",
        "method": "session/update",
        "params": {
          "sessionId": "foo",
          "update": {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "bar"}},
        },
      }))
      .await;

    let Some(Incoming::Update(notification)) = inbox.recv().await else {
      panic!("expected session update");
    };

    assert_eq!(
      notification,
      v1::SessionNotification::new(
        "foo",
        v1::SessionUpdate::AgentMessageChunk(v1::ContentChunk::new(
          "bar".into()
        )),
      ),
    );
  }
}

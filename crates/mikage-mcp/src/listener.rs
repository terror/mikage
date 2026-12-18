use super::*;

pub struct Listener {
  pub task: JoinHandle<()>,
  pub url: String,
}

impl Listener {
  pub async fn bind(
    address: SocketAddr,
    credentials: Arc<Credentials>,
    registry: Registry,
  ) -> Result<Self> {
    ensure!(address.ip().is_loopback(), error::NonLoopback { address });

    let listener = TcpListener::bind(address)
      .await
      .context(error::Bind { address })?;

    let local = listener.local_addr().context(error::Bind { address })?;

    let service = StreamableHttpService::new(
      move || Ok(Handler(registry.clone())),
      Arc::new(NeverSessionManager::default()),
      StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_sse_keep_alive(None),
    );

    let task = tokio::spawn(async move {
      while let Ok((stream, _)) = listener.accept().await {
        let service = service.clone();

        let credentials = credentials.clone();

        tokio::spawn(async move {
          hyper::server::conn::http1::Builder::new()
            .serve_connection(
              TokioIo::new(stream),
              hyper::service::service_fn(move |request| {
                let service = service.clone();
                let credentials = credentials.clone();
                async move {
                  Ok::<_, Infallible>(
                    Self::handle(&service, &credentials, request).await,
                  )
                }
              }),
            )
            .await
            .ok();
        });
      }
    });

    Ok(Self {
      task,
      url: format!("http://{local}/mcp"),
    })
  }

  async fn handle(
    service: &StreamableHttpService<Handler, NeverSessionManager>,
    credentials: &Credentials,
    mut request: Request<Incoming>,
  ) -> Response<BoxBody<Bytes, Infallible>> {
    if request.headers().contains_key(header::ORIGIN) {
      return Self::status(StatusCode::FORBIDDEN);
    }

    let caller = request
      .headers()
      .get(header::AUTHORIZATION)
      .and_then(|value| value.to_str().ok())
      .and_then(|value| value.strip_prefix("Bearer "))
      .and_then(|token| credentials.resolve(token));

    let Some(caller) = caller else {
      return Self::status(StatusCode::UNAUTHORIZED);
    };

    request.extensions_mut().insert(caller);

    service.handle(request).await
  }

  fn status(status: StatusCode) -> Response<BoxBody<Bytes, Infallible>> {
    let mut response = Response::new(Full::new(Bytes::new()).boxed());
    *response.status_mut() = status;
    response
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    rmcp::model::ContentBlock,
    tokio::io::{AsyncReadExt, AsyncWriteExt},
  };

  struct Foo;

  impl Tool for Foo {
    fn call(
      &self,
      caller: Caller,
      _arguments: JsonObject,
    ) -> BoxFuture<'_, CallToolResult> {
      Box::pin(async move {
        CallToolResult::success(vec![ContentBlock::text(
          caller.thread.to_string(),
        )])
      })
    }

    fn definition(&self) -> rmcp::model::Tool {
      rmcp::model::Tool::new("foo", "bar", Arc::new(JsonObject::new()))
    }
  }

  async fn status(url: &str, headers: &str) -> String {
    let address = url
      .strip_prefix("http://")
      .unwrap()
      .strip_suffix("/mcp")
      .unwrap();

    let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();

    stream
      .write_all(
        format!(
          "POST /mcp HTTP/1.1\r\nHost: {address}\r\nContent-Length: 0\r\n{headers}Connection: close\r\n\r\n"
        )
        .as_bytes(),
      )
      .await
      .unwrap();

    let mut response = String::new();

    stream.read_to_string(&mut response).await.unwrap();

    response.lines().next().unwrap().to_owned()
  }

  #[tokio::test]
  async fn listener() {
    let credentials = Arc::new(Credentials::default());

    let listener = Listener::bind(
      "127.0.0.1:0".parse().unwrap(),
      credentials.clone(),
      Registry::default()
        .with_instructions("baz")
        .register(Arc::new(Foo)),
    )
    .await
    .unwrap();

    let caller = Caller {
      exposure: Exposure::Direct,
      harness: "foo".parse().unwrap(),
      project: ProjectId::generate(),
      session: SessionId::generate(),
      thread: ThreadId::generate(),
    };

    let token = credentials.issue(caller.clone());

    assert_eq!(status(&listener.url, "").await, "HTTP/1.1 401 Unauthorized");

    assert_eq!(
      status(
        &listener.url,
        &format!("Authorization: Bearer {token}\r\nOrigin: http://foo\r\n")
      )
      .await,
      "HTTP/1.1 403 Forbidden"
    );

    let client = ()
      .serve(StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(listener.url.as_str())
          .auth_header(token),
      ))
      .await
      .unwrap();

    assert_eq!(
      client.peer_info().unwrap().instructions.as_deref(),
      Some("baz"),
    );

    assert_eq!(
      client
        .list_all_tools()
        .await
        .unwrap()
        .into_iter()
        .map(|tool| tool.name.to_string())
        .collect::<Vec<String>>(),
      ["foo"],
    );

    assert_eq!(
      client
        .call_tool(CallToolRequestParams::new("foo"))
        .await
        .unwrap()
        .content[0]
        .as_text()
        .unwrap()
        .text,
      caller.thread.to_string(),
    );

    credentials.revoke(caller.session);

    assert!(client.list_all_tools().await.is_err());

    assert_eq!(
      Listener::bind(
        "0.0.0.0:0".parse().unwrap(),
        credentials,
        Registry::default()
      )
      .await
      .err()
      .unwrap()
      .to_string(),
      "refusing to bind MCP listener to non-loopback `0.0.0.0:0`",
    );
  }
}

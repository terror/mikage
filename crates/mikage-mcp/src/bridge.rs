use super::*;

struct Bridge(RunningService<RoleClient, ()>);

impl ServerHandler for Bridge {
  async fn call_tool(
    &self,
    request: CallToolRequestParams,
    _context: RequestContext<RoleServer>,
  ) -> Result<CallToolResponse, ErrorData> {
    self
      .0
      .call_tool(request)
      .await
      .map(Into::into)
      .map_err(|error| ErrorData::internal_error(error.to_string(), None))
  }

  fn get_info(&self) -> ServerConfig {
    ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
  }

  async fn list_tools(
    &self,
    _request: Option<PaginatedRequestParams>,
    _context: RequestContext<RoleServer>,
  ) -> Result<ListToolsResult, ErrorData> {
    self
      .0
      .list_all_tools()
      .await
      .map(ListToolsResult::with_all_items)
      .map_err(|error| ErrorData::internal_error(error.to_string(), None))
  }
}

pub async fn bridge(
  url: &str,
  token: &str,
  reader: impl AsyncRead + Send + Unpin + 'static,
  writer: impl AsyncWrite + Send + Unpin + 'static,
) -> Result {
  let client = ()
    .serve(StreamableHttpClientTransport::from_config(
      StreamableHttpClientTransportConfig::with_uri(url).auth_header(token),
    ))
    .await
    .map_err(Box::new)
    .context(error::Connect { url })?;

  Bridge(client)
    .serve((reader, writer))
    .await
    .map_err(Box::new)
    .context(error::Serve)?
    .waiting()
    .await
    .context(error::Wait)?;

  Ok(())
}

#[cfg(test)]
mod tests {
  use {super::*, rmcp::model::ContentBlock};

  struct Foo;

  impl Tool for Foo {
    fn call(
      &self,
      _caller: Caller,
      _arguments: JsonObject,
    ) -> BoxFuture<'_, CallToolResult> {
      Box::pin(async {
        CallToolResult::success(vec![ContentBlock::text("bar")])
      })
    }

    fn definition(&self) -> rmcp::model::Tool {
      rmcp::model::Tool::new("foo", "bar", Arc::new(JsonObject::new()))
    }
  }

  #[tokio::test]
  async fn bridge() {
    let credentials = Arc::new(Credentials::default());

    let listener = Listener::bind(
      "127.0.0.1:0".parse().unwrap(),
      credentials.clone(),
      Registry::default().register(Arc::new(Foo)),
    )
    .await
    .unwrap();

    let token = credentials.issue(Caller {
      exposure: Exposure::Direct,
      harness: "foo".parse().unwrap(),
      project: ProjectId::generate(),
      session: SessionId::generate(),
      thread: ThreadId::generate(),
    });

    let (client, server) = tokio::io::duplex(4096);

    let (reader, writer) = tokio::io::split(server);

    tokio::spawn(async move {
      super::bridge(&listener.url, &token, reader, writer)
        .await
        .unwrap();
    });

    let client = ().serve(tokio::io::split(client)).await.unwrap();

    assert_eq!(
      client
        .call_tool(CallToolRequestParams::new("foo"))
        .await
        .unwrap()
        .content[0]
        .as_text()
        .unwrap()
        .text,
      "bar",
    );
  }
}

use {
  mikage_provider::BoxError,
  mikage_provider_acp::{fake::Fake, v1},
  rmcp::{
    ServiceExt,
    model::CallToolRequestParams,
    transport::{
      StreamableHttpClientTransport,
      streamable_http_client::StreamableHttpClientTransportConfig,
    },
  },
};

async fn call(
  server: v1::McpServerHttp,
  tool: String,
) -> Result<String, BoxError> {
  let token = server
    .headers
    .iter()
    .find_map(|header| header.value.strip_prefix("Bearer "))
    .ok_or("the MCP server has no token")?;

  let config = StreamableHttpClientTransportConfig::with_uri(server.url)
    .auth_header(token);

  let client =
    ().serve(StreamableHttpClientTransport::from_config(config))
      .await?;

  let result = client.call_tool(CallToolRequestParams::new(tool)).await?;

  Ok(
    result
      .content
      .iter()
      .filter_map(|content| Some(content.as_text()?.text.as_str()))
      .collect(),
  )
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
  let fake = Fake {
    args: std::env::args().skip(1).collect(),
    env: std::env::vars().collect(),
    tools: |server, tool| Box::pin(call(server, tool)),
  };

  std::process::exit(
    fake
      .run(tokio::io::stdin(), tokio::io::stdout(), tokio::io::stderr())
      .await,
  );
}

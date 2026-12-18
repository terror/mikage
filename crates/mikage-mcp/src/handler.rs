use super::*;

#[derive(Clone)]
pub struct Handler(pub Registry);

impl Handler {
  fn caller(context: &RequestContext<RoleServer>) -> Option<Caller> {
    context
      .extensions
      .get::<http::request::Parts>()?
      .extensions
      .get::<Caller>()
      .cloned()
  }
}

impl ServerHandler for Handler {
  async fn call_tool(
    &self,
    request: CallToolRequestParams,
    context: RequestContext<RoleServer>,
  ) -> Result<CallToolResponse, ErrorData> {
    let caller = Self::caller(&context)
      .ok_or_else(|| ErrorData::invalid_request("missing caller", None))?;

    let tool = self.0.get(&request.name).ok_or_else(|| {
      ErrorData::invalid_params(
        format!("unknown tool `{}`", request.name),
        None,
      )
    })?;

    Ok(
      tool
        .call(caller, request.arguments.unwrap_or_default())
        .await
        .into(),
    )
  }

  fn get_info(&self) -> ServerConfig {
    ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
  }

  fn list_tools(
    &self,
    _request: Option<PaginatedRequestParams>,
    _context: RequestContext<RoleServer>,
  ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
    std::future::ready(Ok(ListToolsResult::with_all_items(
      self.0.definitions(),
    )))
  }
}

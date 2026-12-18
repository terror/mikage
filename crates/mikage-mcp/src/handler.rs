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

    let result = self
      .0
      .call(caller, &request.name, request.arguments.unwrap_or_default())
      .await
      .ok_or_else(|| {
        ErrorData::invalid_params(
          format!("unknown tool `{}`", request.name),
          None,
        )
      })?;

    Ok(result.into())
  }

  fn get_info(&self) -> ServerConfig {
    let config =
      ServerConfig::new(ServerCapabilities::builder().enable_tools().build());

    match self.0.instructions() {
      Some(instructions) => config.with_instructions(instructions),
      None => config,
    }
  }

  fn list_tools(
    &self,
    _request: Option<PaginatedRequestParams>,
    context: RequestContext<RoleServer>,
  ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
    std::future::ready(
      Self::caller(&context)
        .ok_or_else(|| ErrorData::invalid_request("missing caller", None))
        .map(|caller| {
          ListToolsResult::with_all_items(self.0.definitions(caller.exposure))
        }),
    )
  }
}

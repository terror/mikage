use super::*;

pub trait TypedTool: Send + Sync + 'static {
  const DESCRIPTION: &'static str;

  const DIRECT: bool = false;

  const NAME: &'static str;

  type Arguments: DeserializeOwned + JsonSchema + Send;

  type Error: Display;

  type Output: JsonSchema + Serialize;

  fn annotations() -> Option<ToolAnnotations> {
    None
  }

  fn run(
    &self,
    caller: Caller,
    arguments: Self::Arguments,
  ) -> impl Future<Output = Result<Self::Output, Self::Error>> + Send;
}

impl<T: TypedTool> Tool for T {
  fn call(
    &self,
    caller: Caller,
    arguments: JsonObject,
  ) -> BoxFuture<'_, CallToolResult> {
    Box::pin(async move {
      let result =
        match serde_json::from_value::<T::Arguments>(arguments.into()) {
          Ok(arguments) => self
            .run(caller, arguments)
            .await
            .map_err(|error| error.to_string()),
          Err(error) => Err(error.to_string()),
        };

      match result {
        Ok(output) => {
          CallToolResult::structured(serde_json::to_value(output).unwrap())
        }
        Err(message) => {
          CallToolResult::error(vec![ContentBlock::text(message)])
        }
      }
    })
  }

  fn definition(&self) -> rmcp::model::Tool {
    let tool = rmcp::model::Tool::new(
      T::NAME,
      T::DESCRIPTION,
      Arc::new(JsonObject::new()),
    )
    .with_input_schema::<T::Arguments>()
    .with_output_schema::<T::Output>();

    match T::annotations() {
      Some(annotations) => tool.with_annotations(annotations),
      None => tool,
    }
  }

  fn direct(&self) -> bool {
    T::DIRECT
  }
}

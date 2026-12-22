use super::*;

pub trait TypedTool: Send + Sync + 'static {
  const DESCRIPTION: &'static str;

  const DIRECT: bool = false;

  const NAME: &'static str;

  type Arguments: DeserializeOwned + JsonSchema + Send;

  type Error: std::error::Error;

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
            .map_err(|error| ErrorChain(&error).to_string()),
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

#[cfg(test)]
mod tests {
  use super::*;

  struct Foo;

  impl TypedTool for Foo {
    const DESCRIPTION: &'static str = "foo";

    const NAME: &'static str = "foo";

    type Arguments = JsonObject;

    type Error = Error;

    type Output = Value;

    fn run(
      &self,
      _: Caller,
      _: JsonObject,
    ) -> impl Future<Output = Result<Value, Error>> + Send {
      std::future::ready(Err(io::Error::other("bar")).context(error::Bind {
        address: SocketAddr::from(([127, 0, 0, 1], 0)),
      }))
    }
  }

  #[tokio::test]
  async fn error_causes() {
    assert_eq!(
      Foo.call(caller(Exposure::Direct), JsonObject::new()).await,
      CallToolResult::error(vec![ContentBlock::text(
        "failed to bind MCP listener to `127.0.0.1:0`: bar",
      )]),
    );
  }
}

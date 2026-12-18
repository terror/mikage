use super::*;

#[derive(Clone, Default)]
pub struct Registry {
  instructions: Option<String>,
  tools: BTreeMap<String, Arc<dyn Tool>>,
}

impl Registry {
  const CALL: &'static str = "tool_call";

  const RESULTS: usize = 10;

  const SCHEMA_BUDGET: usize = 8000;

  const SEARCH: &'static str = "tool_search";

  pub async fn call(
    &self,
    caller: Caller,
    name: &str,
    arguments: JsonObject,
  ) -> Option<CallToolResult> {
    match name {
      Self::CALL => Some(self.proxy(caller, arguments).await),
      Self::SEARCH => Some(Self::search(self, &arguments)),
      name => Some(self.tools.get(name)?.call(caller, arguments).await),
    }
  }

  pub fn definitions(&self, exposure: Exposure) -> Vec<rmcp::model::Tool> {
    match exposure {
      Exposure::Direct => {
        self.tools.values().map(|tool| tool.definition()).collect()
      }
      Exposure::Proxy => self
        .tools
        .values()
        .filter(|tool| tool.direct())
        .map(|tool| tool.definition())
        .chain(Self::meta())
        .collect(),
    }
  }

  fn failure(message: String) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
  }

  pub fn instructions(&self) -> Option<&str> {
    self.instructions.as_deref()
  }

  fn meta() -> [rmcp::model::Tool; 2] {
    let schema = |value: Value| Arc::new(value.as_object().unwrap().clone());

    [
      rmcp::model::Tool::new(
        Self::CALL,
        "Call a mikage tool found with tool_search.",
        schema(json!({
          "additionalProperties": false,
          "properties": {
            "arguments": {
              "description": "Arguments for the tool, matching its input schema.",
              "type": "object",
            },
            "name": {"description": "The tool to call.", "type": "string"},
          },
          "required": ["name"],
          "type": "object",
        })),
      ),
      rmcp::model::Tool::new(
        Self::SEARCH,
        "Search mikage tools by name or description. Returns matching tools \
         with their input schemas; call one with tool_call.",
        schema(json!({
          "additionalProperties": false,
          "properties": {
            "query": {"maxLength": 500, "minLength": 1, "type": "string"},
          },
          "required": ["query"],
          "type": "object",
        })),
      ),
    ]
  }

  async fn proxy(
    &self,
    caller: Caller,
    arguments: JsonObject,
  ) -> CallToolResult {
    let Some(name) = arguments.get("name").and_then(Value::as_str) else {
      return Self::failure("`name` must be a string".into());
    };

    if name == Self::CALL || name == Self::SEARCH {
      return Self::failure(format!("`{}` cannot call `{name}`", Self::CALL));
    }

    let arguments = match arguments.get("arguments") {
      None => JsonObject::new(),
      Some(Value::Object(arguments)) => arguments.clone(),
      Some(_) => return Self::failure("`arguments` must be an object".into()),
    };

    match self.tools.get(name) {
      Some(tool) => tool.call(caller, arguments).await,
      None => Self::failure(format!("unknown tool `{name}`")),
    }
  }

  #[must_use]
  pub fn register(mut self, tool: Arc<dyn Tool>) -> Self {
    self.tools.insert(tool.definition().name.to_string(), tool);
    self
  }

  fn search(&self, arguments: &JsonObject) -> CallToolResult {
    let query = arguments
      .get("query")
      .and_then(Value::as_str)
      .unwrap_or_default()
      .to_lowercase();

    let terms = query.split_whitespace().collect::<Vec<&str>>();

    let mut matches = self
      .tools
      .values()
      .map(|tool| {
        let definition = tool.definition();

        let name = definition.name.to_lowercase();

        let description = definition
          .description
          .as_deref()
          .unwrap_or_default()
          .to_lowercase();

        let score = terms
          .iter()
          .map(|term| {
            u32::from(name.contains(term)) * 3
              + u32::from(description.contains(term))
          })
          .sum::<u32>()
          + u32::from(name == query) * 100;

        (score, definition)
      })
      .filter(|(score, _)| *score > 0)
      .collect::<Vec<(u32, rmcp::model::Tool)>>();

    matches
      .sort_by(|(a, x), (b, y)| b.cmp(a).then_with(|| x.name.cmp(&y.name)));

    let mut budget = Self::SCHEMA_BUDGET;

    let tools = matches
      .into_iter()
      .take(Self::RESULTS)
      .map(|(_, definition)| {
        let mut entry = json!({
          "description": definition.description,
          "name": definition.name,
        });

        let schema = Value::Object((*definition.input_schema).clone());

        let size = schema.to_string().len();

        if size <= budget {
          budget -= size;
          entry["inputSchema"] = schema;
        }

        entry
      })
      .collect::<Vec<Value>>();

    CallToolResult::structured(json!({ "tools": tools }))
  }

  #[must_use]
  pub fn with_instructions(mut self, instructions: &str) -> Self {
    self.instructions = Some(instructions.into());
    self
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  struct Foo(&'static str, &'static str, bool);

  impl Tool for Foo {
    fn call(
      &self,
      _caller: Caller,
      arguments: JsonObject,
    ) -> BoxFuture<'_, CallToolResult> {
      Box::pin(async move {
        CallToolResult::success(vec![ContentBlock::text(format!(
          "{} {}",
          self.0,
          Value::Object(arguments),
        ))])
      })
    }

    fn definition(&self) -> rmcp::model::Tool {
      rmcp::model::Tool::new(self.0, self.1, Arc::new(JsonObject::new()))
    }

    fn direct(&self) -> bool {
      self.2
    }
  }

  fn registry() -> Registry {
    Registry::default()
      .register(Arc::new(Foo("foo", "bar baz", true)))
      .register(Arc::new(Foo("bar", "qux", false)))
      .register(Arc::new(Foo("baz", "foo", false)))
  }

  fn text(result: &CallToolResult) -> (&str, bool) {
    (
      &result.content[0].as_text().unwrap().text,
      result.is_error == Some(true),
    )
  }

  #[test]
  fn definitions() {
    #[track_caller]
    fn case(exposure: Exposure, expected: &[&str]) {
      assert_eq!(
        registry()
          .definitions(exposure)
          .into_iter()
          .map(|tool| tool.name.to_string())
          .collect::<Vec<String>>(),
        expected,
      );
    }

    case(Exposure::Direct, &["bar", "baz", "foo"]);
    case(Exposure::Proxy, &["foo", "tool_call", "tool_search"]);
  }

  #[tokio::test]
  async fn proxy() {
    async fn case(arguments: Value, expected: (&str, bool)) {
      let result = registry()
        .call(
          caller(),
          "tool_call",
          arguments.as_object().unwrap().clone(),
        )
        .await
        .unwrap();

      assert_eq!(text(&result), expected);
    }

    case(json!({"name": "bar"}), ("bar {}", false)).await;
    case(
      json!({"arguments": {"foo": 1}, "name": "baz"}),
      ("baz {\"foo\":1}", false),
    )
    .await;
    case(json!({}), ("`name` must be a string", true)).await;
    case(
      json!({"name": "tool_search"}),
      ("`tool_call` cannot call `tool_search`", true),
    )
    .await;
    case(
      json!({"arguments": [], "name": "bar"}),
      ("`arguments` must be an object", true),
    )
    .await;
    case(json!({"name": "qux"}), ("unknown tool `qux`", true)).await;
  }

  fn caller() -> Caller {
    Caller {
      exposure: Exposure::Proxy,
      harness: "foo".parse().unwrap(),
      project: ProjectId::generate(),
      session: SessionId::generate(),
      thread: ThreadId::generate(),
    }
  }

  #[test]
  fn search() {
    #[track_caller]
    fn case(query: &str, expected: &Value) {
      assert_eq!(
        registry()
          .search(json!({ "query": query }).as_object().unwrap())
          .structured_content
          .unwrap(),
        *expected,
      );
    }

    case(
      "foo",
      &json!({"tools": [
        {"description": "bar baz", "inputSchema": {}, "name": "foo"},
        {"description": "foo", "inputSchema": {}, "name": "baz"},
      ]}),
    );
    case(
      "baz qux",
      &json!({"tools": [
        {"description": "foo", "inputSchema": {}, "name": "baz"},
        {"description": "qux", "inputSchema": {}, "name": "bar"},
        {"description": "bar baz", "inputSchema": {}, "name": "foo"},
      ]}),
    );
    case("bob", &json!({"tools": []}));
  }
}

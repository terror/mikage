use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arguments {}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Definition {
  default: Option<String>,
  description: String,
  key: String,
  kind: String,
  risk: String,
  scopes: Vec<String>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct HarnessSummary {
  args: Vec<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  base: Option<String>,
  builtin: bool,
  enabled: bool,
  env: Vec<String>,
  label: String,
  name: String,
  program: String,
  secrets: Vec<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  status: Option<String>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Output {
  definitions: Vec<Definition>,
  harnesses: Vec<HarnessSummary>,
  settings: Vec<Setting>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub(crate) struct Setting {
  key: String,
  source: String,
  #[schemars(with = "Option<serde_json::Value>")]
  #[serde(skip_serializing_if = "Option::is_none")]
  value: Option<SettingValue>,
}

impl Setting {
  fn hidden(key: &SettingKey) -> bool {
    match key {
      SettingKey::Env { .. }
      | SettingKey::McpArgs { .. }
      | SettingKey::McpEnv { .. }
      | SettingKey::McpHeader { .. }
      | SettingKey::McpSecret { .. }
      | SettingKey::McpUrl { .. }
      | SettingKey::Secret { .. } => true,
      SettingKey::Args { .. }
      | SettingKey::Base { .. }
      | SettingKey::BranchPrefix
      | SettingKey::Cleanup
      | SettingKey::DeleteInactive
      | SettingKey::DeleteLogs
      | SettingKey::DeleteMerged
      | SettingKey::DeleteUnchanged
      | SettingKey::Enabled { .. }
      | SettingKey::Favorites { .. }
      | SettingKey::Harness
      | SettingKey::Hidden { .. }
      | SettingKey::Keep
      | SettingKey::KeepAwake
      | SettingKey::Label { .. }
      | SettingKey::McpCommand { .. }
      | SettingKey::McpEnabled { .. }
      | SettingKey::Option { .. }
      | SettingKey::Program { .. }
      | SettingKey::Reprobe
      | SettingKey::SettleInactive
      | SettingKey::StartFromRemote
      | SettingKey::Suggestions
      | SettingKey::Summaries
      | SettingKey::TextHarness
      | SettingKey::TextModel { .. }
      | SettingKey::Titles => false,
    }
  }
}

pub(crate) struct ListSettings(pub(crate) Gate);

impl ListSettings {
  fn list(&self, caller: &Caller) -> Output {
    let harnesses = self.0.harness_infos();

    let state = self.0.state();

    let state = state.borrow();

    Output {
      definitions: mikage_protocol::Definition::all()
        .map(|definition| Definition {
          default: definition.default.map(str::to_owned),
          description: definition.description.into(),
          key: definition.key.into(),
          kind: <&str>::from(definition.kind).into(),
          risk: <&str>::from(definition.risk).into(),
          scopes: definition
            .scopes
            .iter()
            .map(|scope| <&str>::from(*scope).to_owned())
            .collect(),
        })
        .collect(),
      harnesses: harnesses
        .into_iter()
        .map(|harness| HarnessSummary {
          status: state.harnesses().get(&harness.name).map(|probe| {
            serde_json::to_value(probe.status)
              .ok()
              .and_then(|status| status.as_str().map(str::to_owned))
              .unwrap_or_default()
          }),
          args: harness.args,
          base: harness.base.map(|base| base.to_string()),
          builtin: harness.builtin,
          enabled: harness.enabled,
          env: harness.env.into_keys().collect(),
          label: harness.label,
          name: harness.name.to_string(),
          program: harness.program,
          secrets: harness.secrets.into_iter().collect(),
        })
        .collect(),
      settings: state
        .settings()
        .resolved(Scope::Project(caller.project))
        .into_iter()
        .map(|(key, resolved)| Setting {
          key: key.to_string(),
          source: resolved
            .source
            .map_or_else(|| "default".into(), |scope| scope.to_string()),
          value: (!Setting::hidden(&key)).then_some(resolved.value),
        })
        .collect(),
    }
  }
}

impl TypedTool for ListSettings {
  const DESCRIPTION: &'static str = "List mikage's settings: every key a \
    setting can have with its kind, scopes and risk, the values that apply \
    in this project and where each comes from, and the configured harnesses \
    with their program, arguments, environment variable names and status. A \
    setting without a value is set, but can hold a secret, so its value is \
    hidden.";

  const NAME: &'static str = "list_settings";

  type Arguments = Arguments;

  type Error = Infallible;

  type Output = Output;

  fn annotations() -> Option<ToolAnnotations> {
    Some(ToolAnnotations::new().read_only(true))
  }

  fn run(
    &self,
    caller: Caller,
    _arguments: Arguments,
  ) -> impl Future<Output = Result<Output, Infallible>> + Send {
    future::ready(Ok(self.list(&caller)))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture};

  #[tokio::test]
  async fn hidden() {
    let fixture =
      Fixture::with_harnesses(vec![Fixture::harness("foo", &[("BAR", "baz")])]);

    let caller = parent(&fixture).await;

    fixture
      .configure(
        [
          ("harness.foo.env.QUX", "baz".into()),
          ("harness.foo.label", "bar".into()),
          ("harness.foo.secret.BOB", "baz".into()),
          ("mcp.bar.header.Foo", "baz".into()),
          ("mcp.bar.url", "https://foo:baz@bar/baz?foo=baz".into()),
          ("mcp.foo.args", vec!["baz".to_owned()].into()),
          ("mcp.foo.command", "bar".into()),
          ("mcp.foo.enabled", SettingValue::Bool(false)),
          ("mcp.foo.env.BAR", "baz".into()),
          ("mcp.foo.secret.BOB", "baz".into()),
        ]
        .into_iter()
        .map(|(key, value)| Change {
          key: key.parse().unwrap(),
          scope: Scope::Global,
          value: Some(value),
        })
        .collect(),
      )
      .await;

    let output = call(
      &ListSettings(Gate::new(&fixture.orchestrator)),
      caller,
      serde_json::json!({}),
    )
    .await
    .unwrap();

    assert_eq!(
      output["harnesses"][0]["env"],
      serde_json::json!(["BAR", "QUX"]),
    );

    assert_eq!(
      output["settings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|setting| setting["source"] == "global")
        .collect::<Vec<&serde_json::Value>>(),
      [
        &serde_json::json!({"key": "harness.foo.env.QUX", "source": "global"}),
        &serde_json::json!({
          "key": "harness.foo.label",
          "source": "global",
          "value": "bar",
        }),
        &serde_json::json!({"key": "mcp.foo.args", "source": "global"}),
        &serde_json::json!({
          "key": "mcp.foo.command",
          "source": "global",
          "value": "bar",
        }),
        &serde_json::json!({
          "key": "mcp.foo.enabled",
          "source": "global",
          "value": false,
        }),
        &serde_json::json!({"key": "mcp.foo.env.BAR", "source": "global"}),
        &serde_json::json!({"key": "mcp.bar.header.Foo", "source": "global"}),
        &serde_json::json!({"key": "mcp.foo.secret.BOB", "source": "global"}),
        &serde_json::json!({"key": "mcp.bar.url", "source": "global"}),
        &serde_json::json!({
          "key": "harness.foo.secret.BOB",
          "source": "global",
        }),
      ],
    );
  }
}

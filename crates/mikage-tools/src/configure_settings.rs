use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
  #[schemars(description = "The changes to make together, in order.")]
  changes: Vec<ChangeArgument>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChangeArgument {
  #[schemars(description = "A setting key from list_settings, such as \
                            harness.NAME.enabled or harness.NAME.program.")]
  key: String,
  #[schemars(description = "global, or project for this thread's project. \
                            Defaults to project when the key allows it.")]
  scope: Option<ScopeArgument>,
  #[schemars(description = "The new value: a boolean, a whole number, text \
                            or an array of strings, as the key's kind \
                            needs. Leave it out to clear the setting.")]
  value: Option<serde_json::Value>,
}

#[derive(Debug, JsonSchema, PartialEq, Serialize)]
pub struct Output {
  applied: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ScopeArgument {
  Global,
  Project,
}

pub struct ConfigureSettings(pub Orchestrator);

impl TypedTool for ConfigureSettings {
  const DESCRIPTION: &'static str = "Change mikage's settings the way the \
    app's Settings do, such as the default harness or whether titles are \
    generated. Add a harness by setting harness.NAME.program (a local ACP \
    command) or harness.NAME.base (a copy of a built-in harness), turn one \
    on or off with harness.NAME.enabled, and set its label, args and env; \
    serve re-checks it at once. Secret values can only be set by a person.";

  const NAME: &'static str = "configure_settings";

  type Arguments = Arguments;

  type Error = ToolError;

  type Output = Output;

  fn annotations() -> Option<ToolAnnotations> {
    Some(ToolAnnotations::new().destructive(true))
  }

  async fn run(
    &self,
    caller: Caller,
    arguments: Arguments,
  ) -> Result<Output, ToolError> {
    let changes = arguments
      .changes
      .into_iter()
      .map(|change| {
        let key = change.key.parse::<SettingKey>()?;

        let definition = key.definition();

        ensure!(
          definition.risk != Risk::Owner,
          tool_error::SettingOwner { key },
        );

        let project = definition.scopes.contains(&ScopeKind::Project);

        let scope = match change.scope {
          Some(ScopeArgument::Project) => Scope::Project(caller.project),
          None if project => Scope::Project(caller.project),
          Some(ScopeArgument::Global) | None => Scope::Global,
        };

        let value = change
          .value
          .filter(|value| !value.is_null())
          .map(|value| {
            serde_json::from_value::<SettingValue>(value.clone()).map_err(
              |_| {
                tool_error::SettingInvalid {
                  key: key.clone(),
                  kind: definition.kind,
                  value: value.to_string(),
                }
                .build()
              },
            )
          })
          .transpose()?;

        Ok(Change { key, scope, value })
      })
      .collect::<Result<Vec<Change>, ToolError>>()?;

    let applied = changes
      .iter()
      .map(|change| change.key.to_string())
      .collect();

    self
      .0
      .execute(None, Command::ConfigureSettings { changes })
      .await?;

    Ok(Output { applied })
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_orchestration::Fixture, mikage_protocol::ProbeStatus};

  #[tokio::test]
  async fn configure() {
    let fixture = Fixture::default();

    let caller = parent(&fixture).await;

    let tool = ConfigureSettings(fixture.orchestrator.clone());

    let baz = "baz".parse::<HarnessName>().unwrap();

    assert_eq!(
      call(
        &tool,
        caller.clone(),
        serde_json::json!({"changes": [
          {"key": "harness.baz.program", "value": "sh"},
          {"key": "harness.baz.args", "value": ["-c", Fixture::AGENT]},
          {"key": "text.titles", "value": false},
        ]}),
      )
      .await
      .unwrap(),
      serde_json::json!({"applied": [
        "harness.baz.program",
        "harness.baz.args",
        "text.titles",
      ]}),
    );

    let state = fixture
      .wait(|state| {
        state
          .harnesses()
          .get(&baz)
          .is_some_and(|probe| probe.status == ProbeStatus::Ready)
      })
      .await;

    assert!(!state.settings().titles(Some(caller.project)));

    assert!(state.settings().titles(None));

    for (arguments, expected) in [
      (
        serde_json::json!({"changes": [
          {"key": "harness.baz.secret.FOO", "value": "bar"},
        ]}),
        "setting `harness.baz.secret.FOO` can be changed only by a person",
      ),
      (
        serde_json::json!({"changes": [
          {"key": "harness.baz.enabled", "value": {"foo": "bar"}},
        ]}),
        "setting `harness.baz.enabled` must be true or false, not \
         `{\"foo\":\"bar\"}`",
      ),
      (
        serde_json::json!({"changes": [{"key": "foo", "value": "bar"}]}),
        "unknown setting `foo`",
      ),
    ] {
      assert_eq!(
        call(&tool, caller.clone(), arguments).await.unwrap_err(),
        expected,
      );
    }
  }
}

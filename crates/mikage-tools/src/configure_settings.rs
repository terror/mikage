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
                            text.titles or harness.NAME.label.")]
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

impl ConfigureSettings {
  fn risk(&self, key: &SettingKey) -> Risk {
    let SettingKey::Option { harness, option } = key else {
      return key.definition().risk;
    };

    let state = self.0.state();

    let state = state.borrow();

    let probed = state
      .harnesses()
      .get(harness)
      .into_iter()
      .flat_map(|probe| &probe.options);

    let mut options = state
      .sessions()
      .values()
      .filter(|session| session.harness == *harness)
      .flat_map(|session| &session.options)
      .chain(probed)
      .filter(|candidate| candidate.id == *option)
      .peekable();

    if options.peek().is_some()
      && options.all(|option| option.category != Some(Category::Mode))
    {
      Risk::Free
    } else {
      Risk::Ask
    }
  }
}

impl TypedTool for ConfigureSettings {
  const DESCRIPTION: &'static str = "Change mikage's settings the way the \
    app's Settings do, such as the default harness or whether titles are \
    generated. Settings that need a person's approval, such as a harness's \
    program, base, args, env, default permission mode or whether it is \
    enabled, and secret values can only be set by a person.";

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

        match self.risk(&key) {
          Risk::Ask => return tool_error::SettingApproval { key }.fail(),
          Risk::Free => {}
          Risk::Owner => return tool_error::SettingOwner { key }.fail(),
        }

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
  use {super::*, mikage_orchestration::Fixture};

  #[tokio::test]
  async fn configure() {
    let fixture = Fixture::with_harnesses(vec![
      Fixture::harness("foo", &[]),
      Fixture::harness("bar", &[("FAKE_AGENT_CATEGORY", "mode")]),
    ]);

    for harness in ["foo", "bar"] {
      let thread = parent(&fixture).await.thread;

      fixture
        .orchestrator
        .start_session(thread, &harness.parse().unwrap())
        .await
        .unwrap();
    }

    let caller = parent(&fixture).await;

    let tool = ConfigureSettings(fixture.orchestrator.clone());

    assert_eq!(
      call(
        &tool,
        caller.clone(),
        serde_json::json!({"changes": [
          {"key": "text.titles", "value": false},
          {"key": "harness.foo.option.foo", "value": "baz"},
        ]}),
      )
      .await
      .unwrap(),
      serde_json::json!({"applied": ["text.titles", "harness.foo.option.foo"]}),
    );

    let state = fixture.orchestrator.state().borrow().clone();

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
          {"key": "harness.baz.program", "value": "sh"},
        ]}),
        "setting `harness.baz.program` needs a person's approval",
      ),
      (
        serde_json::json!({"changes": [
          {"key": "harness.bar.option.foo", "value": "baz"},
        ]}),
        "setting `harness.bar.option.foo` needs a person's approval",
      ),
      (
        serde_json::json!({"changes": [
          {"key": "harness.foo.option.bar", "value": "baz"},
        ]}),
        "setting `harness.foo.option.bar` needs a person's approval",
      ),
      (
        serde_json::json!({"changes": [
          {"key": "text.titles", "value": {"foo": "bar"}},
        ]}),
        "setting `text.titles` must be true or false, not \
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

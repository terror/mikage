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
  env: BTreeMap<String, String>,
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
  #[schemars(with = "serde_json::Value")]
  value: SettingValue,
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
          env: harness.env,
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
          value: resolved.value,
        })
        .collect(),
    }
  }
}

impl TypedTool for ListSettings {
  const DESCRIPTION: &'static str = "List mikage's settings: every key a \
    setting can have with its kind, scopes and risk, the values that apply \
    in this project and where each comes from, and the configured harnesses \
    with their program, arguments, environment and status.";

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

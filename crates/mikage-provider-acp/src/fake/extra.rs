use super::*;

#[derive(Serialize)]
pub(crate) enum Extra {
  #[serde(rename = "claudeCode", rename_all = "camelCase")]
  ClaudeCode {
    #[serde(skip_serializing_if = "Option::is_none")]
    parent_tool_use_id: Option<&'static str>,
  },
  #[serde(rename = "_claude/model")]
  Model(&'static str),
  #[serde(rename = "quota")]
  Quota { model_usage: [ModelUsage; 1] },
}

impl IntoOption<Meta> for Extra {
  fn into_option(self) -> Option<Meta> {
    json!(self).as_object().cloned()
  }
}

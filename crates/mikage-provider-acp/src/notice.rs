use super::*;

pub(crate) struct Notice;

impl Notice {
  pub(crate) const METHOD: &str = "_claude/sdkMessage";

  const SUBTYPE: &str = "task_notification";

  pub(crate) fn request() -> v1::Meta {
    [(
      "claudeCode".into(),
      json!({
        "emitRawSDKMessages": [{"subtype": Self::SUBTYPE, "type": "system"}],
      }),
    )]
    .into_iter()
    .collect()
  }

  pub(crate) fn summary(params: &Value) -> Option<String> {
    let message = params.get("message")?;

    if message.get("subtype")? != Self::SUBTYPE
      || message.get("reason").is_some()
    {
      return None;
    }

    Some(message.get("summary")?.as_str()?.to_owned())
  }
}

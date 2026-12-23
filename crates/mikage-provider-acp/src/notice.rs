use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", tag = "subtype")]
pub(crate) enum Notice {
  BackgroundTasksChanged {
    tasks: Vec<BackgroundTask>,
  },
  CompactBoundary {
    compact_metadata: CompactMetadata,
  },
  TaskNotification {
    reason: Option<IgnoredAny>,
    summary: String,
  },
}

impl Notice {
  pub(crate) const METHOD: &str = "_claude/sdkMessage";

  pub(crate) fn parse(params: &Value) -> Option<Incoming> {
    match Self::deserialize(params.get("message")?).ok()? {
      Self::BackgroundTasksChanged { tasks } => Some(Incoming::Jobs(
        tasks
          .into_iter()
          .filter(|task| !task.ambient)
          .map(Normalize::normalize)
          .collect(),
      )),
      Self::CompactBoundary {
        compact_metadata:
          CompactMetadata {
            post_tokens,
            pre_tokens,
          },
      } => post_tokens.map(|after| {
        Incoming::Compacted(Reduction {
          after,
          before: pre_tokens,
        })
      }),
      Self::TaskNotification {
        reason: None,
        summary,
      } => Some(Incoming::Finished(summary)),
      Self::TaskNotification {
        reason: Some(_), ..
      } => None,
    }
  }

  pub(crate) fn request() -> v1::Meta {
    let messages = [
      "background_tasks_changed",
      "compact_boundary",
      "task_notification",
    ]
    .map(|subtype| json!({"subtype": subtype, "type": "system"}));

    [("claudeCode".into(), json!({"emitRawSDKMessages": messages}))]
      .into_iter()
      .collect()
  }
}

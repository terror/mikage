use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", tag = "subtype")]
pub(crate) enum Notice {
  ApiRetry {
    attempt: u32,
    error: Option<String>,
    error_status: Option<u16>,
    max_retries: u32,
    retry_delay_ms: f64,
  },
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
      Self::ApiRetry {
        attempt,
        error,
        error_status,
        max_retries,
        retry_delay_ms,
      } => {
        let kind = error
          .filter(|error| error != "unknown")
          .map(|error| error.replace('_', " "));

        let reason = match (error_status, kind) {
          (Some(status), Some(kind)) => format!("HTTP {status} ({kind})"),
          (Some(status), None) => format!("HTTP {status}"),
          (None, Some(kind)) => format!("No HTTP status ({kind})"),
          (None, None) => "No HTTP response".into(),
        };

        let wait = Duration::try_from_secs_f64(retry_delay_ms / 1000.0)
          .ok()
          .and_then(|wait| u64::try_from(wait.as_millis()).ok());

        Some(Incoming::Retrying(Retry {
          attempt,
          limit: Some(max_retries),
          reason,
          state: RetryState::Retrying { wait },
        }))
      }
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
      "api_retry",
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

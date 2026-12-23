use super::*;

#[derive(Serialize)]
#[serde(rename_all = "snake_case", tag = "subtype")]
pub(crate) enum RawNotice {
  ApiRetry {
    attempt: u32,
    error: &'static str,
    error_status: u16,
    max_retries: u32,
    retry_delay_ms: f64,
  },
  BackgroundTasksChanged {
    tasks: Vec<RawTask>,
  },
  CompactBoundary {
    compact_metadata: Value,
  },
  TaskNotification {
    summary: &'static str,
  },
}

impl RawNotice {
  pub(crate) const RETRY: Self = Self::ApiRetry {
    attempt: 1,
    error: "overloaded",
    error_status: 529,
    max_retries: 3,
    retry_delay_ms: 2000.5,
  };
}

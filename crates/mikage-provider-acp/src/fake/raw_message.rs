use super::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawMessage {
  pub(crate) message: RawNotice,
  pub(crate) session_id: SessionId,
}

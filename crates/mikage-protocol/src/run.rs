use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Run {
  pub attachments: Vec<Attachment>,
  pub checkpoint: Option<String>,
  pub origin: Origin,
  pub prompt: String,
  pub rewound: bool,
  pub session: Option<SessionId>,
  pub state: RunState,
  pub steer: bool,
  pub thread: ThreadId,
  pub transcript: Transcript,
}

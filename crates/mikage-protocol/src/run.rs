use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Run {
  pub attachments: Vec<Attachment>,
  pub changes: Vec<FileChange>,
  pub checkpoint: Option<String>,
  pub end: Option<String>,
  pub origin: Origin,
  pub prompt: String,
  pub rewound: bool,
  pub session: Option<SessionId>,
  pub state: RunState,
  pub steer: bool,
  pub thread: ThreadId,
  pub transcript: Transcript,
}

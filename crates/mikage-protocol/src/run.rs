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

impl Run {
  pub fn queued(thread: ThreadId, prompt: String) -> Self {
    Self {
      attachments: Vec::new(),
      changes: Vec::new(),
      checkpoint: None,
      end: None,
      origin: Origin::User,
      prompt,
      rewound: false,
      session: None,
      state: RunState::Queued,
      steer: false,
      thread,
      transcript: Transcript::default(),
    }
  }
}

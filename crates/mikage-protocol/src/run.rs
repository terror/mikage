use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Run {
  pub attachments: Vec<Attachment>,
  pub changes: Vec<FileChange>,
  pub checkpoint: Option<String>,
  pub end: Option<String>,
  pub ended: Option<Timestamp>,
  pub fresh: bool,
  pub origin: Origin,
  pub prompt: String,
  pub rewound: bool,
  pub session: Option<SessionId>,
  #[serde(skip)]
  pub started: Option<Timestamp>,
  pub state: RunState,
  pub steer: bool,
  #[serde(skip)]
  pub steered: Option<RunId>,
  pub suggestion: Option<String>,
  pub summaries: BTreeMap<usize, String>,
  pub thread: ThreadId,
  pub transcript: Transcript,
}

impl Run {
  pub const SUGGESTION_LEN: usize = 120;

  pub const SUMMARY_LEN: usize = 60;

  #[must_use]
  pub fn closed(&self) -> Vec<Range<usize>> {
    let items = self.transcript.items();

    self
      .transcript
      .groups()
      .into_iter()
      .filter(|group| {
        !self.state.is_active()
          || items[group.end..]
            .iter()
            .any(|item| matches!(item, Item::Message { .. }))
      })
      .collect()
  }

  #[must_use]
  pub fn finished(&self) -> Option<Timestamp> {
    self.started.and(self.ended)
  }

  #[must_use]
  pub fn message(&self) -> String {
    if !self.prompt.trim().is_empty() {
      return self.prompt.clone();
    }

    self
      .attachments
      .iter()
      .map(Attachment::name)
      .collect::<Vec<&str>>()
      .join(", ")
  }

  #[must_use]
  pub fn opens_session(&self) -> bool {
    self.fresh && !matches!(self.state, RunState::Cancelled | RunState::Queued)
  }

  pub fn queued(thread: ThreadId, prompt: String) -> Self {
    Self {
      attachments: Vec::new(),
      changes: Vec::new(),
      checkpoint: None,
      end: None,
      ended: None,
      fresh: false,
      origin: Origin::User,
      prompt,
      rewound: false,
      session: None,
      started: None,
      state: RunState::Queued,
      steer: false,
      steered: None,
      suggestion: None,
      summaries: BTreeMap::new(),
      thread,
      transcript: Transcript::default(),
    }
  }

  #[must_use]
  pub fn writes(&self) -> bool {
    self.transcript.items().iter().any(
      |item| matches!(item, Item::ToolCall { detail, .. } if detail.kind.writes()),
    )
  }
}

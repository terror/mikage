use super::*;

pub(super) struct Turn<'a> {
  pub(super) attachments: Vec<Attachment>,
  pub(super) end: Option<(i64, RunState, Vec<Item>)>,
  pub(super) fresh: bool,
  pub(super) origin: Origin,
  pub(super) prompt: &'a str,
  pub(super) session: SessionId,
  pub(super) started: i64,
  pub(super) usage: Option<Usage>,
}

impl<'a> Turn<'a> {
  pub(super) fn attach(self, attachment: Attachment) -> Self {
    Self {
      attachments: vec![attachment],
      ..self
    }
  }

  pub(super) fn completed(self, ended: i64, items: Vec<Item>) -> Self {
    self.ended(
      ended,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      items,
    )
  }

  pub(super) fn ended(
    self,
    ended: i64,
    state: RunState,
    items: Vec<Item>,
  ) -> Self {
    Self {
      end: Some((ended, state, items)),
      ..self
    }
  }

  pub(super) fn fresh(self) -> Self {
    Self {
      fresh: true,
      ..self
    }
  }

  pub(super) fn new(session: SessionId, prompt: &'a str, started: i64) -> Self {
    Self {
      attachments: Vec::new(),
      end: None,
      fresh: false,
      origin: Origin::User,
      prompt,
      session,
      started,
      usage: None,
    }
  }

  pub(super) fn origin(self, origin: Origin) -> Self {
    Self { origin, ..self }
  }

  pub(super) fn play(self, s: &mut State, now: i64) -> RunId {
    let started = now - self.started;

    let id = id_at(started);

    let thread = s.model.sessions()[&self.session].thread;

    for event in [
      Event::RunQueued {
        attachments: self.attachments,
        fresh: self.fresh,
        id,
        origin: self.origin,
        prompt: self.prompt.into(),
        steer: false,
        thread,
      },
      Event::RunCheckpointed {
        checkpoint: id.to_string(),
        id,
      },
      Event::RunStarted {
        id,
        prompt: self.prompt.into(),
        session: self.session,
      },
    ] {
      apply_at(s, &event, started);
    }

    if let Some(usage) = self.usage {
      apply(
        s,
        &Event::UsageRecorded {
          at: Timestamp::from(started),
          run: id,
          usage,
        },
      );
    }

    let Some((ended, state, items)) = self.end else {
      return id;
    };

    let content = items
      .iter()
      .flat_map(|item| match item {
        Item::ToolCall { detail, .. } => detail.content.clone(),
        Item::Compaction { .. }
        | Item::Message { .. }
        | Item::Plan { .. }
        | Item::Retry(_)
        | Item::Thought { .. } => Vec::new(),
      })
      .collect::<Vec<ToolContent>>();

    let files = Change::files(&content, &s.model.threads()[&thread].worktree)
      .iter()
      .map(FileDiff::change)
      .collect();

    let transcript = items.into();

    let end = match state {
      RunState::Completed { stop_reason } => Event::RunCompleted {
        id,
        stop_reason,
        transcript,
      },
      RunState::Failed { message } => Event::RunFailed {
        id,
        message,
        transcript,
      },
      RunState::Limited { message, resets } => Event::RunLimited {
        id,
        message,
        resets,
        transcript,
      },
      RunState::Cancelled | RunState::Queued | RunState::Running => {
        unreachable!("a played turn completes, fails or hits a limit")
      }
    };

    for event in [
      Event::RunDiffed {
        checkpoint: format!("{id}-end"),
        files,
        id,
      },
      end,
    ] {
      apply_at(s, &event, now - ended);
    }

    id
  }

  pub(super) fn used(
    self,
    context: ContextWindow,
    cost: f64,
    tokens: Tokens,
  ) -> Self {
    Self {
      usage: Some(Usage {
        context: Some(context),
        cost: Some(Cost {
          amount: cost,
          currency: "USD".into(),
        }),
        model: None,
        tokens,
      }),
      ..self
    }
  }
}

use super::*;

pub(crate) struct Prompt {
  attachments: Vec<Attachment>,
  mode: SendMode,
  origin: Origin,
  text: String,
}

impl Prompt {
  fn check(text: &str, attachments: &[Attachment]) -> Result {
    ensure! {
      !text.trim().is_empty() || !attachments.is_empty(),
      error::PromptEmpty,
    }

    text.parse::<PromptText>()?;

    let sizes = attachments
      .iter()
      .map(|attachment| {
        attachment
          .path()
          .metadata()
          .ok()
          .filter(std::fs::Metadata::is_file)
          .map(|metadata| (attachment, metadata.len()))
          .context(error::AttachmentNotFound {
            attachment: attachment.clone(),
          })
      })
      .collect::<Result<Vec<(&Attachment, u64)>>>()?;

    Ok(Attachment::admit(sizes)?)
  }

  pub(crate) fn continuation() -> Self {
    Self {
      attachments: Vec::new(),
      mode: SendMode::Steer,
      origin: Origin::User,
      text: Continuation.render(),
    }
  }

  pub(crate) fn edited(self, id: RunId) -> Event {
    Event::RunEdited {
      attachments: self.attachments,
      id,
      prompt: self.text,
    }
  }

  pub(crate) fn is_user(&self) -> bool {
    self.origin.is_user()
  }

  pub(crate) fn mode(self, mode: SendMode) -> Self {
    Self { mode, ..self }
  }

  pub(crate) fn new(
    origin: Origin,
    text: String,
    attachments: Vec<Attachment>,
  ) -> Result<Self> {
    Self::check(&text, &attachments)?;

    Ok(Self {
      attachments,
      mode: SendMode::Queue,
      origin,
      text,
    })
  }

  pub(crate) fn queued(
    self,
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
  ) -> (RunId, Commit) {
    let run = RunId::generate();

    (
      run,
      Commit::new()
        .effect(
          Effect::StartTurn {
            harness,
            run,
            thread,
          }
          .enqueue(command),
        )
        .event(Event::RunQueued {
          attachments: self.attachments,
          fresh: self.mode == SendMode::Fresh,
          id: run,
          origin: self.origin,
          prompt: self.text,
          steer: self.mode == SendMode::Steer,
          thread,
        }),
    )
  }

  pub(crate) fn report(id: TaskId, task: &Task, outcome: &TaskOutcome) -> Self {
    Self {
      attachments: Vec::new(),
      mode: SendMode::Queue,
      origin: Origin::Task { task: id },
      text: format!(
        "<task_result task=\"{id}\" thread=\"{}\" title=\"{}\" status=\"{}\">\n{}\n</task_result>",
        task.child,
        task.title,
        outcome.name(),
        outcome.text().unwrap_or_default(),
      ),
    }
  }

  pub(crate) fn steers(&self) -> bool {
    self.mode == SendMode::Steer
  }

  pub(crate) fn title(&self) -> String {
    PromptText::title(&self.text, &self.attachments)
  }
}

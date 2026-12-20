use super::*;

impl State {
  pub(super) fn item_updated(
    &mut self,
    index: usize,
    item: &Item,
    run: RunId,
  ) -> Result<(), StateError> {
    ensure! {
      self.running_run(run)?.transcript.set(index, item.clone()),
      state_error::ItemIndex { index, run },
    }

    Ok(())
  }

  pub(super) fn run_cancelled(&mut self, id: RunId) -> Result<(), StateError> {
    self.queued_run(id)?.state = RunState::Cancelled;

    Ok(())
  }

  pub(super) fn run_checkpointed(
    &mut self,
    checkpoint: &str,
    id: RunId,
  ) -> Result<(), StateError> {
    self.queued_run(id)?.checkpoint = Some(checkpoint.into());

    Ok(())
  }

  pub(super) fn run_completed(
    &mut self,
    id: RunId,
    stop_reason: StopReason,
    transcript: &Transcript,
  ) -> Result<(), StateError> {
    let run = self.running_run(id)?;

    if !transcript.is_empty() {
      run.transcript.clone_from(transcript);
    }

    run.state = RunState::Completed { stop_reason };

    Ok(())
  }

  pub(super) fn run_diffed(
    &mut self,
    checkpoint: &str,
    files: &[FileChange],
    id: RunId,
  ) -> Result<(), StateError> {
    let run = self.running_run(id)?;

    ensure! {
      run.checkpoint.is_some(),
      state_error::RunNoCheckpoint { id },
    }

    ensure! {
      run.end.is_none(),
      state_error::RunDiffed { id },
    }

    run.end = Some(checkpoint.into());

    files.clone_into(&mut run.changes);

    Ok(())
  }

  pub(super) fn run_failed(
    &mut self,
    id: RunId,
    message: &str,
    transcript: &Transcript,
  ) -> Result<(), StateError> {
    let run = self.run(id)?;

    ensure! {
      run.state.is_active(),
      state_error::RunFinished { id },
    }

    if !transcript.is_empty() {
      run.transcript.clone_from(transcript);
    }

    run.state = RunState::Failed {
      message: message.into(),
    };

    Ok(())
  }

  pub(super) fn run_queued(
    &mut self,
    attachments: &[Attachment],
    id: RunId,
    origin: Origin,
    prompt: &str,
    steer: bool,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    ensure! {
      !self.runs.contains_key(&id),
      state_error::RunExists { id },
    }

    self.open_thread(thread)?;

    self.runs.insert(
      id,
      Run {
        attachments: attachments.to_vec(),
        origin,
        steer,
        ..Run::queued(thread, prompt.into())
      },
    );

    Ok(())
  }

  pub(super) fn run_started(
    &mut self,
    id: RunId,
    prompt: &str,
    session: SessionId,
  ) -> Result<(), StateError> {
    let thread = self.idle_session(session)?.thread;

    match self.runs.get(&id) {
      Some(run) => {
        ensure! {
          run.state == RunState::Queued,
          state_error::RunExists { id },
        }

        ensure! {
          run.thread == thread,
          state_error::SessionThread {
            session,
            thread: run.thread,
          },
        }
      }
      None => {
        self.runs.insert(id, Run::queued(thread, prompt.into()));
      }
    }

    let run = self.runs.get_mut(&id).unwrap();

    run.session = Some(session);

    run.state = RunState::Running;

    Ok(())
  }

  pub(super) fn steps_summarized(
    &mut self,
    first: usize,
    id: RunId,
    summary: &str,
  ) -> Result<(), StateError> {
    let run = self.run(id)?;

    ensure! {
      !summary.trim().is_empty() && summary.chars().count() <= Run::SUMMARY_LEN,
      state_error::SummaryLength {
        max: Run::SUMMARY_LEN,
        run: id,
      },
    }

    ensure! {
      run.closed().iter().any(|group| group.start == first),
      state_error::StepsOpen { first, run: id },
    }

    run.summaries.insert(first, summary.into());

    Ok(())
  }
}

use super::*;

impl State {
  pub(super) fn automation_created(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    spec: &AutomationSpec,
  ) -> Result<(), StateError> {
    ensure! {
      !self.automations.contains_key(&id),
      state_error::AutomationExists { id },
    }

    self.check_automation(id, spec)?;

    self.automations.insert(
      id,
      Automation {
        next,
        paused: false,
        runs: Vec::new(),
        skipped: None,
        spec: spec.clone(),
      },
    );

    Ok(())
  }

  pub(super) fn automation_deleted(
    &mut self,
    id: AutomationId,
  ) -> Result<(), StateError> {
    self
      .automations
      .remove(&id)
      .context(state_error::AutomationNotFound { id })?;

    Ok(())
  }

  pub(super) fn automation_paused(
    &mut self,
    id: AutomationId,
  ) -> Result<(), StateError> {
    let automation = self.automation(id)?;

    ensure! {
      !automation.paused,
      state_error::AutomationPaused { id },
    }

    automation.next = None;

    automation.paused = true;

    Ok(())
  }

  pub(super) fn automation_resumed(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
  ) -> Result<(), StateError> {
    let automation = self.automation(id)?;

    ensure! {
      automation.paused,
      state_error::AutomationNotPaused { id },
    }

    automation.next = next;

    automation.paused = false;

    Ok(())
  }

  pub(super) fn automation_skipped(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    reason: &str,
  ) -> Result<(), StateError> {
    let automation = self.automation(id)?;

    automation.next = next;

    automation.skipped = Some(reason.into());

    Ok(())
  }

  pub(super) fn automation_triggered(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    run: RunId,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.thread_run(thread, run)?;

    let automation = self.automation(id)?;

    automation.next = next;

    automation.runs.push(run);

    automation.skipped = None;

    Ok(())
  }

  pub(super) fn automation_updated(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    spec: &AutomationSpec,
  ) -> Result<(), StateError> {
    self.automation(id)?;

    self.check_automation(id, spec)?;

    let automation = self.automation(id)?;

    automation.next = next;

    automation.spec = spec.clone();

    Ok(())
  }

  fn check_automation(
    &self,
    id: AutomationId,
    spec: &AutomationSpec,
  ) -> Result<(), StateError> {
    ensure! {
      !spec.title.trim().is_empty(),
      state_error::AutomationTitleEmpty { id },
    }

    ensure! {
      !spec.prompt.trim().is_empty(),
      state_error::AutomationPromptEmpty { id },
    }

    ensure! {
      self.projects.contains_key(&spec.project),
      state_error::ProjectNotFound { id: spec.project },
    }

    if let Destination::Thread { thread } = spec.destination {
      let candidate = self
        .threads
        .get(&thread)
        .context(state_error::ThreadNotFound { id: thread })?;

      ensure! {
        candidate.state == ThreadState::Open,
        state_error::ThreadClosed { id: thread },
      }

      ensure! {
        candidate.project == spec.project,
        state_error::ThreadProject { project: spec.project, thread },
      }
    }

    Ok(())
  }
}

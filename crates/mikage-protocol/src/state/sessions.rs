use super::*;

impl State {
  pub(super) fn session_commands(
    &mut self,
    commands: &[SlashCommand],
    id: SessionId,
  ) -> Result<(), StateError> {
    commands.clone_into(&mut self.running_session(id)?.commands);

    Ok(())
  }

  pub(super) fn session_configured(
    &mut self,
    id: SessionId,
    options: &[ConfigOption],
  ) -> Result<(), StateError> {
    options.clone_into(&mut self.running_session(id)?.options);

    Ok(())
  }

  pub(super) fn session_ended(
    &mut self,
    id: SessionId,
  ) -> Result<(), StateError> {
    self.idle_session(id)?.state = SessionState::Ended;

    Ok(())
  }

  pub(super) fn session_started(
    &mut self,
    capabilities: &Capabilities,
    harness: &HarnessName,
    id: SessionId,
    native: Option<&str>,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    ensure! {
      !self.sessions.contains_key(&id),
      state_error::SessionExists { id },
    }

    self
      .open_thread(thread)?
      .harness
      .get_or_insert_with(|| harness.clone());

    self.sessions.insert(
      id,
      Session {
        capabilities: capabilities.clone(),
        commands: Vec::new(),
        harness: harness.clone(),
        native: native.map(Into::into),
        options: Vec::new(),
        state: SessionState::Running,
        thread,
      },
    );

    Ok(())
  }
}

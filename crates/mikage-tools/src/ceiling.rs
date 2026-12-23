use super::*;

pub(crate) struct Ceiling {
  mode: String,
  option: String,
}

impl Ceiling {
  fn above<'a>(&self, state: &'a State, thread: ThreadId) -> Option<&'a str> {
    let session = state
      .sessions()
      .values()
      .rfind(|session| session.thread == thread)?;

    let option = Category::Mode.find(&session.options)?;

    let chosen = option.chosen(&state.threads()[&thread].config);

    let drifted = session.state == SessionState::Running
      && option
        .ceiling(chosen)
        .is_some_and(|mode| mode != option.current);

    [Some(chosen), drifted.then_some(option.current.as_str())]
      .into_iter()
      .flatten()
      .find(|mode| !self.admits(mode))
  }

  fn admits(&self, mode: &str) -> bool {
    mode == self.mode || Access::within(mode, &self.mode)
  }

  pub(crate) fn automation(
    &self,
    state: &State,
    id: AutomationId,
    automation: &Automation,
  ) -> Result<(), ToolError> {
    let mode = automation
      .thread
      .and_then(|thread| self.above(state, thread));

    match mode {
      Some(mode) => tool_error::AutomationAboveSession {
        ceiling: self.mode.clone(),
        id,
        mode,
      }
      .fail(),
      None => Ok(()),
    }
  }

  pub(crate) fn config(
    &self,
    config: &BTreeMap<String, String>,
  ) -> Result<(), ToolError> {
    let mode = config.get(&self.option).map_or("", String::as_str);

    ensure! {
      self.admits(mode),
      tool_error::ModeAboveSession {
        ceiling: self.mode.clone(),
        mode,
      },
    }

    Ok(())
  }

  pub(crate) fn fill(
    &self,
    mut config: BTreeMap<String, String>,
  ) -> BTreeMap<String, String> {
    config
      .entry(self.option.clone())
      .or_insert_with(|| self.mode.clone());

    config
  }

  pub(crate) fn full(&self) -> bool {
    Access::of(&self.mode) == Some(Access::Full)
  }

  pub(crate) fn of(state: &State, session: SessionId) -> Option<Self> {
    Category::Mode
      .find(&state.sessions().get(&session)?.options)
      .map(|option| Self {
        mode: option.current.clone(),
        option: option.id.clone(),
      })
  }

  pub(crate) fn thread(
    &self,
    state: &State,
    id: ThreadId,
  ) -> Result<(), ToolError> {
    match self.above(state, id) {
      Some(mode) => tool_error::ThreadAboveSession {
        ceiling: self.mode.clone(),
        id,
        mode,
      }
      .fail(),
      None => Ok(()),
    }
  }
}

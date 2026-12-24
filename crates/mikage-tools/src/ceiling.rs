use super::*;

pub(crate) struct Ceiling {
  mode: String,
  option: String,
}

impl Ceiling {
  fn above<'a>(
    &self,
    state: &'a State,
    session: &'a Session,
  ) -> Option<&'a str> {
    let option = Category::Mode.find(&session.options)?;

    let chosen = option.chosen(&state.threads()[&session.thread].config);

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
    thread: Option<ThreadId>,
    spec: &AutomationSpec,
  ) -> Result<(), ToolError> {
    let session = thread.and_then(|thread| Self::session(state, thread));

    let mode = match session {
      Some(session) => self.above(state, session).map(str::to_owned),
      None => self.unstarted(state, thread, spec),
    };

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

  pub(crate) fn commit(&self) -> Result<(), ToolError> {
    ensure! {
      !Access::of(&self.mode).is_some_and(Access::read_only),
      tool_error::CommitReadOnly { mode: self.mode.clone() },
    }

    Ok(())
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

  fn session(state: &State, thread: ThreadId) -> Option<&Session> {
    state
      .sessions()
      .values()
      .rfind(|session| session.thread == thread)
  }

  pub(crate) fn thread(
    &self,
    state: &State,
    id: ThreadId,
  ) -> Result<(), ToolError> {
    let session = Self::session(state, id);

    match session.and_then(|session| self.above(state, session)) {
      Some(mode) => tool_error::ThreadAboveSession {
        ceiling: self.mode.clone(),
        id,
        mode,
      }
      .fail(),
      None => Ok(()),
    }
  }

  fn unstarted(
    &self,
    state: &State,
    thread: Option<ThreadId>,
    spec: &AutomationSpec,
  ) -> Option<String> {
    let probe = state.harnesses().get(&spec.harness);

    let option = probe.and_then(|probe| Category::Mode.find(&probe.options));

    if option.is_none()
      && probe.is_some_and(|probe| probe.status == ProbeStatus::Ready)
    {
      return None;
    }

    let thread = thread.and_then(|thread| state.threads().get(&thread));

    let defaults = if thread.is_some_and(|thread| thread.harness.is_some()) {
      BTreeMap::new()
    } else {
      state.settings().config(Some(spec.project), &spec.harness)
    };

    let id = option.map_or(&self.option, |option| &option.id);

    let mode = thread
      .map_or(&spec.config, |thread| &thread.config)
      .get(id)
      .or_else(|| defaults.get(id))
      .or_else(|| option.map(|option| &option.current))
      .map_or("unknown", String::as_str);

    (!self.admits(mode)).then(|| mode.to_owned())
  }
}

use super::*;

pub(crate) struct Ceiling {
  mode: String,
  option: String,
}

impl Ceiling {
  fn admits(&self, mode: &str) -> bool {
    mode == self.mode || Access::within(mode, &self.mode)
  }

  pub(crate) fn apply(
    &self,
    mut config: BTreeMap<String, String>,
  ) -> Result<BTreeMap<String, String>, ToolError> {
    let mode = config
      .entry(self.option.clone())
      .or_insert_with(|| self.mode.clone());

    ensure! {
      self.admits(mode),
      tool_error::ModeAboveSession {
        ceiling: self.mode.clone(),
        mode: mode.clone(),
      },
    }

    Ok(config)
  }

  pub(crate) fn check(
    &self,
    state: &State,
    id: AutomationId,
    automation: &Automation,
  ) -> Result<(), ToolError> {
    let mode = automation.thread.and_then(|thread| {
      let option = state
        .sessions()
        .values()
        .rfind(|session| session.thread == thread)
        .and_then(|session| Category::Mode.find(&session.options))?;

      Some(
        state.threads()[&thread]
          .config
          .get(&option.id)
          .unwrap_or(&option.current),
      )
    });

    if let Some(mode) = mode {
      ensure! {
        self.admits(mode),
        tool_error::AutomationAboveSession {
          ceiling: self.mode.clone(),
          id,
          mode: mode.clone(),
        },
      }
    }

    Ok(())
  }

  pub(crate) fn of(state: &State, session: SessionId) -> Option<Self> {
    Category::Mode
      .find(&state.sessions().get(&session)?.options)
      .map(|option| Self {
        mode: option.current.clone(),
        option: option.id.clone(),
      })
  }
}

use super::*;

pub(crate) struct Ceiling {
  mode: String,
  option: String,
}

impl Ceiling {
  pub(crate) fn apply(
    &self,
    mut config: BTreeMap<String, String>,
  ) -> Result<BTreeMap<String, String>, ToolError> {
    let mode = config
      .entry(self.option.clone())
      .or_insert_with(|| self.mode.clone());

    ensure! {
      *mode == self.mode || ConfigOption::within(mode, &self.mode),
      tool_error::ModeAboveSession {
        ceiling: self.mode.clone(),
        mode: mode.clone(),
      },
    }

    Ok(config)
  }

  pub(crate) fn of(state: &State, session: SessionId) -> Option<Self> {
    state
      .sessions()
      .get(&session)?
      .options
      .iter()
      .find(|option| option.is_mode())
      .map(|option| Self {
        mode: option.current.clone(),
        option: option.id.clone(),
      })
  }
}

use super::*;

#[derive(Debug, Default)]
pub(crate) struct AutomationForm {
  pub(crate) error: Option<String>,
  pub(crate) harness: Option<HarnessName>,
  pub(crate) kind: ScheduleKind,
  pub(crate) open: bool,
  pub(crate) project: Option<ProjectId>,
  pub(crate) prompt: TextEdit,
  pub(crate) schedule: TextEdit,
  pub(crate) title: TextEdit,
}

impl AutomationForm {
  const TITLE: usize = 60;

  pub(crate) fn spec(
    &self,
    harness: HarnessName,
    project: Option<ProjectId>,
  ) -> Result<AutomationSpec, String> {
    let prompt = self.prompt.text.trim();

    if prompt.is_empty() {
      return Err("Enter a prompt.".into());
    }

    let project = project.ok_or("Open a project first.")?;

    let schedule = self.kind.schedule(self.schedule.text.trim())?;

    let title = match self.title.text.trim() {
      "" => prompt
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(Self::TITLE)
        .collect(),
      title => title.into(),
    };

    Ok(AutomationSpec {
      destination: Destination::NewThread,
      harness,
      project,
      prompt: prompt.into(),
      schedule,
      title,
    })
  }
}

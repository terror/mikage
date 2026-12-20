use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
  global: Layer,
  projects: BTreeMap<ProjectId, Layer>,
}

impl Settings {
  pub const HARNESS: &str = "claude-code";

  pub const REPROBE: Duration = Duration::from_mins(5);

  #[must_use]
  pub fn config(
    &self,
    project: Option<ProjectId>,
    harness: &HarnessName,
  ) -> BTreeMap<String, String> {
    let mut config =
      self.global.config.get(harness).cloned().unwrap_or_default();

    if let Some(overrides) = self
      .project(project)
      .and_then(|layer| layer.config.get(harness))
    {
      config.extend(overrides.clone());
    }

    config
  }

  pub(crate) fn configure(
    &mut self,
    project: Option<ProjectId>,
    setting: &Setting,
  ) -> Result<(), StateError> {
    let layer = match project {
      Some(project) => {
        ensure! {
          !matches!(setting, Setting::Reprobe { .. }),
          state_error::ReprobeScoped { project },
        }

        self.projects.entry(project).or_default()
      }
      None => &mut self.global,
    };

    layer.set(setting);

    Ok(())
  }

  #[must_use]
  pub fn harness(&self, project: Option<ProjectId>) -> HarnessName {
    self
      .project(project)
      .and_then(|layer| layer.harness.clone())
      .or_else(|| self.global.harness.clone())
      .unwrap_or_else(|| Self::HARNESS.parse().unwrap())
  }

  #[must_use]
  pub fn layer(&self, project: Option<ProjectId>) -> Option<&Layer> {
    match project {
      Some(_) => self.project(project),
      None => Some(&self.global),
    }
  }

  fn project(&self, project: Option<ProjectId>) -> Option<&Layer> {
    self.projects.get(&project?)
  }

  #[must_use]
  pub fn reprobe(&self) -> Duration {
    self.global.reprobe.map_or(Self::REPROBE, |minutes| {
      Duration::from_mins(minutes.get().into())
    })
  }
}

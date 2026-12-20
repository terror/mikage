use super::*;

impl State {
  pub(super) fn setting_changed(
    &mut self,
    key: &SettingKey,
    scope: Scope,
    value: Option<&SettingValue>,
  ) -> Result<(), StateError> {
    if let Scope::Project(project) = scope {
      ensure! {
        self.projects.contains_key(&project),
        state_error::ProjectNotFound { id: project },
      }
    }

    self.settings.change(scope, key, value)?;

    Ok(())
  }
}

use super::*;

impl State {
  fn create_project(
    &mut self,
    id: ProjectId,
    project: Project,
  ) -> Result<(), StateError> {
    ensure! {
      !self.projects.contains_key(&id),
      state_error::ProjectExists { id },
    }

    ensure! {
      !self.projects.values().any(|other| other.root == project.root),
      state_error::ProjectRootExists { root: project.root },
    }

    self.projects.insert(id, project);

    Ok(())
  }

  pub(super) fn project_created(
    &mut self,
    id: ProjectId,
    name: &str,
    root: &Utf8Path,
  ) -> Result<(), StateError> {
    self.create_project(
      id,
      Project {
        name: name.into(),
        root: root.into(),
        scratch: false,
      },
    )
  }

  pub(super) fn project_removed(
    &mut self,
    id: ProjectId,
  ) -> Result<(), StateError> {
    ensure! {
      self.projects.contains_key(&id),
      state_error::ProjectNotFound { id },
    }

    ensure! {
      !self.threads.values().any(|thread| thread.project == id)
        && !self
          .automations
          .values()
          .any(|automation| automation.spec.project == id),
      state_error::ProjectNotEmpty { id },
    }

    self.projects.remove(&id);

    self.settings.remove(Scope::Project(id));

    Ok(())
  }

  pub(super) fn scratch_created(
    &mut self,
    id: ProjectId,
    root: &Utf8Path,
  ) -> Result<(), StateError> {
    if let Some(existing) = self.scratch() {
      return state_error::ScratchExists { id: existing }.fail();
    }

    self.create_project(
      id,
      Project {
        name: Project::SCRATCH.into(),
        root: root.into(),
        scratch: true,
      },
    )
  }
}

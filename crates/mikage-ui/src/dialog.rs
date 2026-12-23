use super::*;

#[derive(Debug)]
pub(crate) enum Dialog {
  AddProject(AddProject),
  AddProvider(AddProvider),
  Commit(CommitDialog),
  Confirm(Confirm),
  Rewind(RunId),
  Snooze(SnoozeForm),
}

impl Dialog {
  pub(crate) fn stands(&self, s: &State) -> bool {
    match self {
      Self::AddProject(_) | Self::AddProvider(_) => true,
      Self::Commit(CommitDialog { branch, thread, .. }) => {
        s.thread() == Some(*thread)
          && s
            .model
            .threads()
            .get(thread)
            .is_some_and(|thread| thread.branch == *branch)
      }
      Self::Confirm(Confirm::CloseTerminal { id, thread }) => {
        s.thread() == Some(*thread)
          && s.drawer().and_then(|drawer| drawer.terminal(*id)).is_some()
      }
      Self::Confirm(
        Confirm::Commit { branch, thread, .. }
        | Confirm::Push { branch, thread },
      ) => {
        s.thread() == Some(*thread)
          && s
            .model
            .threads()
            .get(thread)
            .is_some_and(|thread| thread.branch.as_ref() == Some(branch))
      }
      Self::Confirm(Confirm::DeleteThread(thread)) => {
        s.model.threads().contains_key(thread)
      }
      Self::Confirm(Confirm::DeleteThreads(threads)) => threads
        .iter()
        .any(|thread| s.model.threads().contains_key(thread)),
      Self::Confirm(Confirm::Provider { harness, .. }) => {
        s.harnesses.iter().any(|info| info.name == *harness)
      }
      Self::Confirm(Confirm::RemoveProject(project)) => {
        s.model.projects().contains_key(project)
      }
      Self::Rewind(run) => s
        .thread()
        .is_some_and(|thread| s.turns(thread).contains(run)),
      Self::Snooze(form) => form
        .threads
        .iter()
        .any(|thread| s.model.threads().contains_key(thread)),
    }
  }
}

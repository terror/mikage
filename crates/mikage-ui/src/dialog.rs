use super::*;

#[derive(Debug)]
pub(crate) enum Dialog {
  AddProject(AddProject),
  AddProvider(AddProvider),
  Commit(CommitDialog),
  Confirm(Confirm),
  McpServer(McpForm),
  Rewind(RunId),
  Snooze(SnoozeForm),
}

impl Dialog {
  pub(crate) fn stands(&self, s: &State) -> bool {
    match self {
      Self::AddProject(_)
      | Self::AddProvider(_)
      | Self::McpServer(McpForm { editing: None, .. }) => true,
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
      Self::Confirm(Confirm::DeleteThreads(threads)) => threads
        .iter()
        .any(|thread| s.model.threads().contains_key(thread)),
      Self::Confirm(Confirm::McpServer(server))
      | Self::McpServer(McpForm {
        editing: Some(server),
        ..
      }) => s
        .model
        .settings()
        .mcp_servers()
        .iter()
        .any(|info| info.name == *server),
      Self::Confirm(Confirm::Provider { harness, .. }) => {
        s.harnesses.iter().any(|info| info.name == *harness)
      }
      Self::Confirm(Confirm::RemoveProject(project)) => {
        s.model.projects().contains_key(project)
      }
      Self::Confirm(Confirm::Restart) => {
        matches!(s.updates, Updates::Ready(_)) && s.busy() > 0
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

impl Form for Dialog {
  fn phase_mut(&mut self) -> Option<&mut FormPhase> {
    match self {
      Self::AddProject(form) => Some(&mut form.phase),
      Self::AddProvider(form) => Some(&mut form.instance.phase),
      Self::Commit(dialog) => Some(&mut dialog.phase),
      Self::Confirm(_) | Self::Rewind(_) => None,
      Self::McpServer(form) => Some(&mut form.instance.phase),
      Self::Snooze(form) => Some(&mut form.phase),
    }
  }

  fn submission(&self, s: &State) -> Result<Submission, String> {
    match self {
      Self::AddProject(form) => form.command().map(Submission::Command),
      Self::AddProvider(form) => form.submission(&s.builtins),
      Self::Commit(dialog) => Ok(dialog.submission()),
      Self::Confirm(_) | Self::Rewind(_) => Ok(Submission::Nothing),
      Self::McpServer(form) => form
        .changes(&s.model.settings().mcp_servers())
        .map(Submission::from),
      Self::Snooze(form) => form.submission(s),
    }
  }
}

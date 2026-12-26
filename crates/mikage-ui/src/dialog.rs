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
  pub(crate) fn accepted(self, s: &mut State) {
    match self {
      Self::AddProvider(AddProvider { step, .. }) => match step {
        AddStep::Config(harness) => {
          s.provider_settings.discard();
          s.provider_settings.select(harness);
        }
        AddStep::Identity | AddStep::Provider => {}
      },
      Self::AddProject(_)
      | Self::Commit(_)
      | Self::Confirm(_)
      | Self::McpServer(_)
      | Self::Rewind(_)
      | Self::Snooze(_) => {}
    }
  }

  pub(crate) fn edited(edit: &TextEdit) -> bool {
    edit.history_len() != (0, 0)
  }

  pub(crate) fn enter_submits(&self) -> bool {
    match self {
      Self::AddProject(_)
      | Self::AddProvider(_)
      | Self::Commit(_)
      | Self::Confirm(_)
      | Self::McpServer(_)
      | Self::Rewind(_) => false,
      Self::Snooze(_) => true,
    }
  }

  pub(crate) fn focus(&self) -> Option<&'static str> {
    match self {
      Self::AddProject(_) => Some(component::project_form::SUBJECT),
      Self::AddProvider(_) | Self::Confirm(_) | Self::Rewind(_) => None,
      Self::Commit(_) => Some(CommitDialog::FIELD),
      Self::McpServer(form) => Some(match (&form.editing, form.kind) {
        (None, _) => "mcp-form/name",
        (Some(_), McpKind::Command) => "mcp-form/command",
        (Some(_), McpKind::Url) => "mcp-form/url",
      }),
      Self::Snooze(_) => Some(SnoozeForm::FIELD),
    }
  }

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
      Self::Confirm(Confirm::Quit) => s.drawers.jobs() > 0,
      Self::Confirm(Confirm::RemoveProject(project)) => {
        s.model.projects().contains_key(project)
      }
      Self::Confirm(Confirm::Restart) => {
        matches!(s.updates, Updates::Ready(_))
          && s.busy() + s.drawers.jobs() > 0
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

  pub(crate) fn typed(&self) -> bool {
    match self {
      Self::AddProject(form) => [&form.location, &form.subject]
        .into_iter()
        .any(Self::edited),
      Self::AddProvider(form) => {
        Self::edited(&form.id) || form.instance.typed()
      }
      Self::Commit(dialog) => Self::edited(&dialog.message),
      Self::Confirm(_) | Self::Rewind(_) => false,
      Self::McpServer(form) => {
        [&form.name, &form.url].into_iter().any(Self::edited)
          || form.instance.typed()
      }
      Self::Snooze(form) => {
        [&form.date, &form.time].into_iter().any(Self::edited)
      }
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
      Self::AddProject(form) => form.command().map(match form.kind {
        AddKind::Clone => Submission::Command,
        AddKind::New => Submission::Visit,
      }),
      Self::AddProvider(form) => form.submission(&s.builtins),
      Self::Commit(dialog) => dialog.submission(),
      Self::Confirm(_) | Self::Rewind(_) => Ok(Submission::Nothing),
      Self::McpServer(form) => form
        .changes(&s.model.settings().mcp_servers())
        .map(Submission::from),
      Self::Snooze(form) => form.submission(s),
    }
  }
}

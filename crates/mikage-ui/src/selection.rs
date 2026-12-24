use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Selection {
  Automations,
  Inbox,
  None,
  Project(ProjectId),
  Thread(ThreadId),
}

impl Selection {
  pub(crate) fn exists(self, model: &mikage_protocol::State) -> bool {
    match self {
      Self::Automations | Self::Inbox | Self::None => true,
      Self::Project(project) => model.projects().contains_key(&project),
      Self::Thread(thread) => model.threads().contains_key(&thread),
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Automations => "automations",
      Self::Inbox => "inbox",
      Self::None => "none",
      Self::Project(_) => "project",
      Self::Thread(_) => "thread",
    }
  }

  pub(crate) fn opened(response: &Response) -> Option<Self> {
    match response {
      Response::AutomationOpened { thread }
      | Response::AutomationTriggered { thread, .. }
      | Response::ThreadCreated { thread } => Some(Self::Thread(*thread)),
      Response::ProjectOpened { project } => Some(Self::Project(*project)),
      Response::AutomationCreated { .. }
      | Response::Branches { .. }
      | Response::CleanupStarted { .. }
      | Response::CloneStarted { .. }
      | Response::Delegated { .. }
      | Response::Diff { .. }
      | Response::Done
      | Response::File { .. }
      | Response::Files { .. }
      | Response::Harnesses { .. }
      | Response::Machine { .. }
      | Response::RunQueued { .. } => None,
    }
  }

  pub(crate) fn thread(self) -> Option<ThreadId> {
    match self {
      Self::Automations | Self::Inbox | Self::None | Self::Project(_) => None,
      Self::Thread(thread) => Some(thread),
    }
  }
}

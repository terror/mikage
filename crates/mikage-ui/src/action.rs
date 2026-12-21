use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
  ArchiveThread,
  ChangeAppearance,
  CopyBranch,
  CopyOther,
  CopyPath,
  CopyThread,
  CopyThreadId,
  DeleteThread,
  FindInThread,
  ForkThread,
  NewScratchThread,
  NewThread,
  NewThreadIn,
  OpenAutomations,
  OpenEditor,
  OpenFolder,
  PinThread,
  RemoveProject,
  Retry,
  Review,
  ScopeSidebar,
  SettleThread,
  SnoozeThread,
  ToggleDetails,
  ToggleGrouping,
  ToggleInspector,
  ToggleSidebar,
  ToggleTerminal,
  WakeThread,
}

impl Action {
  pub(crate) const ALL: [Self; 26] = [
    Self::NewThread,
    Self::NewThreadIn,
    Self::NewScratchThread,
    Self::Review,
    Self::Retry,
    Self::FindInThread,
    Self::ForkThread,
    Self::CopyThread,
    Self::PinThread,
    Self::SettleThread,
    Self::SnoozeThread,
    Self::WakeThread,
    Self::ArchiveThread,
    Self::DeleteThread,
    Self::RemoveProject,
    Self::CopyOther,
    Self::OpenEditor,
    Self::OpenFolder,
    Self::OpenAutomations,
    Self::ChangeAppearance,
    Self::ToggleDetails,
    Self::ToggleInspector,
    Self::ToggleTerminal,
    Self::ToggleSidebar,
    Self::ScopeSidebar,
    Self::ToggleGrouping,
  ];

  pub(crate) const COPY_OTHER: [Self; 3] =
    [Self::CopyThreadId, Self::CopyBranch, Self::CopyPath];

  pub(crate) fn available(self, s: &State) -> bool {
    match self {
      Self::ChangeAppearance
      | Self::NewScratchThread
      | Self::NewThreadIn
      | Self::OpenAutomations
      | Self::OpenFolder
      | Self::ToggleGrouping
      | Self::ToggleSidebar => true,
      Self::CopyOther
      | Self::CopyPath
      | Self::CopyThread
      | Self::CopyThreadId
      | Self::FindInThread
      | Self::ToggleDetails
      | Self::ToggleInspector
      | Self::ToggleTerminal => s.thread().is_some(),
      Self::CopyBranch => s
        .thread()
        .and_then(|thread| s.model.threads().get(&thread))
        .is_some_and(|thread| thread.branch.is_some()),
      Self::ForkThread => {
        s.thread().and_then(|thread| s.forkable(thread)).is_some()
      }
      Self::NewThread => s.project().is_some(),
      Self::RemoveProject => Self::removal(s).is_some(),
      Self::ScopeSidebar => !s.model.projects().is_empty(),
      Self::PinThread => s.thread().is_some_and(|thread| {
        s.model.threads().get(&thread).is_some_and(|thread| {
          thread.pinned || thread.state == ThreadState::Open
        })
      }),
      Self::OpenEditor => {
        s.thread().is_some() && s.editors.get(s.editor).is_some()
      }
      Self::Retry => s.failed().is_some(),
      Self::Review => s.projects().into_iter().any(|project| {
        s.threads(project)
          .into_iter()
          .any(|(_, status)| status == Status::NeedsYou)
      }),
      Self::SettleThread => s
        .thread()
        .is_some_and(|thread| s.model.threads().contains_key(&thread)),
      Self::ArchiveThread | Self::DeleteThread => {
        s.thread().is_some_and(|thread| s.idle(thread))
      }
      Self::SnoozeThread => s.thread().is_some_and(|thread| {
        s.model.threads().get(&thread).is_some_and(|thread| {
          thread.state == ThreadState::Open && thread.snoozed.is_none()
        })
      }),
      Self::WakeThread => s.thread().is_some_and(|thread| {
        s.model
          .threads()
          .get(&thread)
          .is_some_and(|thread| thread.snoozed.is_some())
      }),
    }
  }

  pub(crate) fn clip(self, s: &State) -> Option<String> {
    let thread = s.thread()?;

    match self {
      Self::CopyBranch => s.model.threads().get(&thread)?.branch.clone(),
      Self::CopyPath => {
        Some(s.model.threads().get(&thread)?.worktree.to_string())
      }
      Self::CopyThread => Some(s.markdown(thread)),
      Self::CopyThreadId => Some(thread.to_string()),
      Self::ArchiveThread
      | Self::ChangeAppearance
      | Self::CopyOther
      | Self::DeleteThread
      | Self::FindInThread
      | Self::ForkThread
      | Self::NewScratchThread
      | Self::NewThread
      | Self::NewThreadIn
      | Self::OpenAutomations
      | Self::OpenEditor
      | Self::OpenFolder
      | Self::PinThread
      | Self::RemoveProject
      | Self::Retry
      | Self::Review
      | Self::ScopeSidebar
      | Self::SettleThread
      | Self::SnoozeThread
      | Self::ToggleDetails
      | Self::ToggleGrouping
      | Self::ToggleInspector
      | Self::ToggleSidebar
      | Self::ToggleTerminal
      | Self::WakeThread => None,
    }
  }

  pub(crate) fn detail(self, s: &State) -> Option<String> {
    match self {
      Self::CopyThread => s
        .thread()
        .and_then(|thread| s.model.threads().get(&thread))
        .map(|thread| thread.title.clone()),
      Self::ArchiveThread
      | Self::ChangeAppearance
      | Self::CopyBranch
      | Self::CopyOther
      | Self::CopyPath
      | Self::CopyThreadId
      | Self::DeleteThread
      | Self::FindInThread
      | Self::ForkThread
      | Self::NewScratchThread
      | Self::NewThread
      | Self::NewThreadIn
      | Self::OpenAutomations
      | Self::OpenEditor
      | Self::OpenFolder
      | Self::PinThread
      | Self::RemoveProject
      | Self::Retry
      | Self::Review
      | Self::ScopeSidebar
      | Self::SettleThread
      | Self::SnoozeThread
      | Self::ToggleDetails
      | Self::ToggleGrouping
      | Self::ToggleInspector
      | Self::ToggleSidebar
      | Self::ToggleTerminal
      | Self::WakeThread => None,
    }
  }

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::ArchiveThread => &component::glyph::ARCHIVE,
      Self::ChangeAppearance => &component::glyph::MONITOR,
      Self::CopyBranch => &component::glyph::BRANCH,
      Self::CopyOther => &component::glyph::COPY,
      Self::CopyPath | Self::OpenFolder => &component::glyph::FOLDER,
      Self::CopyThread => &component::glyph::FILE,
      Self::CopyThreadId => &component::glyph::HASH,
      Self::DeleteThread | Self::RemoveProject => &component::glyph::TRASH,
      Self::FindInThread => &component::glyph::SEARCH,
      Self::ForkThread => &component::glyph::FORK,
      Self::NewScratchThread | Self::NewThread | Self::NewThreadIn => {
        &component::glyph::COMPOSE
      }
      Self::OpenAutomations | Self::SnoozeThread => &component::glyph::CLOCK,
      Self::OpenEditor => &component::glyph::PENCIL,
      Self::PinThread => &component::glyph::PIN,
      Self::ScopeSidebar => &component::glyph::FILTER,
      Self::Retry => &component::glyph::ARROW_UP,
      Self::Review => &component::glyph::EYE,
      Self::SettleThread => &component::glyph::CHECK,
      Self::ToggleDetails => &component::glyph::DETAILS,
      Self::ToggleGrouping => &component::glyph::ROWS,
      Self::ToggleInspector => &component::glyph::PANEL,
      Self::ToggleSidebar => &component::glyph::SIDEBAR,
      Self::ToggleTerminal => &component::glyph::PANEL_BOTTOM,
      Self::WakeThread => &component::glyph::SUN,
    }
  }

  pub(crate) fn keys(self) -> &'static [&'static str] {
    match self {
      Self::ChangeAppearance => &["⌥", "⇧", "⌘", "A"],
      Self::ArchiveThread
      | Self::CopyBranch
      | Self::CopyOther
      | Self::CopyPath
      | Self::CopyThreadId
      | Self::DeleteThread
      | Self::ForkThread
      | Self::NewThreadIn
      | Self::OpenAutomations
      | Self::OpenEditor
      | Self::RemoveProject
      | Self::ScopeSidebar
      | Self::SnoozeThread
      | Self::ToggleDetails
      | Self::ToggleGrouping
      | Self::WakeThread => &[],
      Self::CopyThread => &["⇧", "⌘", "C"],
      Self::FindInThread => &["⌘", "F"],
      Self::NewScratchThread => &["⌥", "⌘", "N"],
      Self::NewThread => &["⇧", "⌘", "N"],
      Self::OpenFolder => &["⌘", "O"],
      Self::PinThread => &["⇧", "⌘", "P"],
      Self::Retry => &["⌘", "R"],
      Self::Review => &["⇧", "⌘", "A"],
      Self::SettleThread => &["⇧", "⌘", "S"],
      Self::ToggleInspector => &["⌘", "D"],
      Self::ToggleSidebar => &["⌘", "B"],
      Self::ToggleTerminal => &["⌘", "J"],
    }
  }

  pub(crate) fn name(self, s: &State) -> String {
    match self {
      Self::ArchiveThread => {
        if s
          .thread()
          .and_then(|thread| s.model.threads().get(&thread))
          .is_some_and(|thread| thread.archived)
        {
          "Unarchive thread".into()
        } else {
          "Archive thread".into()
        }
      }
      Self::ChangeAppearance => "Change appearance".into(),
      Self::CopyBranch => "Branch".into(),
      Self::CopyOther => "Copy other".into(),
      Self::CopyPath => "Path".into(),
      Self::CopyThread => "Copy thread".into(),
      Self::CopyThreadId => "Thread ID".into(),
      Self::DeleteThread => "Delete thread".into(),
      Self::FindInThread => "Find in thread".into(),
      Self::ForkThread => "Fork from last response".into(),
      Self::NewScratchThread => "New thread without a project".into(),
      Self::NewThread => s
        .project()
        .and_then(|project| s.model.projects().get(&project))
        .map_or_else(
          || "New thread".into(),
          |project| format!("New thread in {}", project.name),
        ),
      Self::NewThreadIn => "New thread in...".into(),
      Self::OpenAutomations => "Open automations".into(),
      Self::OpenEditor => s.editors.get(s.editor).map_or_else(
        || "Open in editor".into(),
        |editor| format!("Open in {}", editor.name),
      ),
      Self::OpenFolder => "Add project".into(),
      Self::PinThread => {
        if s
          .thread()
          .and_then(|thread| s.model.threads().get(&thread))
          .is_some_and(|thread| thread.pinned)
        {
          "Unpin thread".into()
        } else {
          "Pin thread".into()
        }
      }
      Self::RemoveProject => Self::removal(s)
        .and_then(|project| s.model.projects().get(&project))
        .map_or_else(
          || "Remove project".into(),
          |project| format!("Remove project {}", project.name),
        ),
      Self::Retry => "Retry failed run".into(),
      Self::Review => "Go to what needs you".into(),
      Self::ScopeSidebar => "Scope sidebar to a project".into(),
      Self::SettleThread => {
        if Self::settled(s).is_some() {
          "Un-settle thread".into()
        } else {
          "Settle thread".into()
        }
      }
      Self::SnoozeThread => "Snooze thread".into(),
      Self::ToggleDetails => "Toggle thread details".into(),
      Self::ToggleGrouping => match s.grouping {
        Grouping::Flat => "Group sidebar threads by project".into(),
        Grouping::Project => "Ungroup sidebar threads".into(),
      },
      Self::ToggleInspector => "Toggle diff panel".into(),
      Self::ToggleSidebar => "Toggle sidebar".into(),
      Self::ToggleTerminal => "Toggle terminal".into(),
      Self::WakeThread => "Wake thread".into(),
    }
  }

  pub(crate) fn page(self) -> Option<Page> {
    match self {
      Self::ChangeAppearance => Some(Page::Appearance),
      Self::CopyOther => Some(Page::CopyOther),
      Self::NewThreadIn => Some(Page::Projects),
      Self::ScopeSidebar => Some(Page::Scope),
      Self::SnoozeThread => Some(Page::Snooze),
      Self::ArchiveThread
      | Self::CopyBranch
      | Self::CopyPath
      | Self::CopyThread
      | Self::CopyThreadId
      | Self::DeleteThread
      | Self::FindInThread
      | Self::ForkThread
      | Self::NewScratchThread
      | Self::NewThread
      | Self::OpenAutomations
      | Self::OpenEditor
      | Self::OpenFolder
      | Self::PinThread
      | Self::RemoveProject
      | Self::Retry
      | Self::Review
      | Self::SettleThread
      | Self::ToggleDetails
      | Self::ToggleGrouping
      | Self::ToggleInspector
      | Self::ToggleSidebar
      | Self::ToggleTerminal
      | Self::WakeThread => None,
    }
  }

  pub(crate) fn perform(self, s: &mut State, tx: &mut Tx) -> bool {
    if !self.available(s) {
      return false;
    }

    match self {
      Self::ArchiveThread => {
        if let Some(thread) = s.thread() {
          s.archive(thread);
        }
      }
      Self::ChangeAppearance
      | Self::CopyOther
      | Self::NewThreadIn
      | Self::ScopeSidebar
      | Self::SnoozeThread => {
        s.open_palette(self.page(), tx);
      }
      Self::CopyBranch
      | Self::CopyPath
      | Self::CopyThread
      | Self::CopyThreadId => {
        let Some(text) = self.clip(s) else {
          return false;
        };
        tx.copy(text);
      }
      Self::DeleteThread => s.deleting = s.thread(),
      Self::FindInThread => s.open_find(tx),
      Self::ForkThread => {
        if let Some(thread) = s.thread() {
          s.fork(thread, None);
        }
      }
      Self::NewScratchThread => {
        s.start_scratch();
        tx.focus_when_shown("composer", false);
      }
      Self::NewThread => {
        if let Some(project) = s.project() {
          s.select(Selection::Project(project));
          tx.focus_when_shown("composer", false);
        }
      }
      Self::OpenEditor => {
        if let Some(editor) = s.editors.get(s.editor).copied()
          && let Some(thread) =
            s.thread().and_then(|thread| s.model.threads().get(&thread))
        {
          editor.open(&thread.worktree);
        }
      }
      Self::OpenAutomations => s.select(Selection::Automations),
      Self::OpenFolder => State::browse(tx),
      Self::PinThread => {
        if let Some(thread) = s.thread() {
          s.pin(thread);
        }
      }
      Self::RemoveProject => s.removing = Self::removal(s),
      Self::Retry => {
        if let Some(run) = s.failed() {
          s.retry(run);
        }
      }
      Self::Review => return s.attend(),
      Self::SettleThread => {
        if let Some(thread) = Self::settled(s) {
          s.reopen(thread);
        } else if let Some(thread) = s.thread() {
          s.close(thread);
        }
      }
      Self::ToggleDetails => s.details = s.details.toggle(),
      Self::ToggleGrouping => s.grouping = s.grouping.toggle(),
      Self::ToggleInspector => s.inspect(),
      Self::ToggleSidebar => s.sidebar = s.sidebar.toggle(),
      Self::ToggleTerminal => {
        if let Some(id) = s.toggle_terminal() {
          tx.focus_when_shown(format!("terminal-{id}"), false);
        }
      }
      Self::WakeThread => {
        if let Some(thread) = s.thread() {
          s.snooze(thread, None);
        }
      }
    }

    true
  }

  fn removal(s: &State) -> Option<ProjectId> {
    match s.selection {
      Selection::Automations | Selection::Inbox => None,
      Selection::None | Selection::Project(_) | Selection::Thread(_) => {
        s.project().filter(|project| s.removable(*project))
      }
    }
  }

  fn settled(s: &State) -> Option<ThreadId> {
    s.thread().filter(|thread| {
      s.model
        .threads()
        .get(thread)
        .is_some_and(|thread| thread.state == ThreadState::Closed)
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn available() {
    #[track_caller]
    fn case(action: Action, expected: bool) {
      let mut state = State::new();

      scene::hero(&mut state);

      assert_eq!(action.available(&state), expected);
    }

    case(Action::ChangeAppearance, true);
    case(Action::CopyOther, false);
    case(Action::CopyPath, false);
    case(Action::FindInThread, false);
    case(Action::NewThread, true);
    case(Action::OpenEditor, false);
  }

  #[test]
  fn clip() {
    #[track_caller]
    fn case(action: Action, expected: Option<&str>) {
      let mut state = State::new();

      scene::demo(&mut state);

      assert_eq!(action.clip(&state).as_deref(), expected);
    }

    case(
      Action::CopyPath,
      Some("/data/worktrees/port-sidebar-to-splitview"),
    );
    case(Action::ToggleSidebar, None);
  }

  #[test]
  fn clip_thread_id() {
    let mut state = State::new();

    scene::demo(&mut state);

    assert_eq!(
      Action::CopyThreadId.clip(&state),
      Some(state.thread().unwrap().to_string()),
    );

    assert_eq!(
      Action::CopyBranch.clip(&state),
      Some(format!("mikage/{}", state.thread().unwrap())),
    );
  }

  #[test]
  fn name() {
    let mut state = State::new();

    scene::demo(&mut state);

    state.editors = vec![Editor {
      app: "Foo",
      name: "Bar",
    }];

    assert_eq!(Action::NewThread.name(&state), "New thread in mikage");

    assert_eq!(Action::OpenEditor.name(&state), "Open in Bar");

    assert_eq!(Action::PinThread.name(&state), "Pin thread");

    assert_eq!(
      Action::CopyThread.detail(&state).as_deref(),
      Some("Port sidebar to SplitView"),
    );

    state.editors.clear();

    assert_eq!(Action::OpenEditor.name(&state), "Open in editor");
  }
}

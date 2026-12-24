use {
  super::*,
  component::{glyph, minimap, sidebar},
};

pub(crate) const DOCUMENTATION: &str = "https://terror.github.io/mikage/docs/";

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
  ActualSize,
  ArchiveThread,
  CancelSetup,
  CheckForUpdates,
  CopyBranch,
  CopyLink,
  CopyPath,
  CopyThread,
  CopyThreadId,
  DeleteThread,
  FindInThread,
  ForkThread,
  GoBack,
  GoForward,
  MarkUnread,
  NewScratchThread,
  NewThread,
  NextThread,
  NextTurn,
  OpenAutomations,
  OpenDocumentation,
  OpenEditor,
  OpenInbox,
  OpenKeybindings,
  OpenPalette,
  OpenSettings,
  OpenUsage,
  Page(Page),
  PinThread,
  PreviousThread,
  PreviousTurn,
  RemoveProject,
  RenameThread,
  Retry,
  Review,
  SettleThread,
  ToggleDetails,
  ToggleGrouping,
  ToggleInspector,
  ToggleSidebar,
  ToggleTerminal,
  WakeThread,
  ZoomIn,
  ZoomOut,
}

impl Action {
  pub(crate) const ALL: [Self; 48] = Self::LISTS.0;

  pub(crate) const COPY_OTHER: [Self; 3] = Self::LISTS.1;

  const LISTS: ([Self; 48], [Self; 3]) = all![
    Self::NewThread,
    Self::Page(Page::Projects),
    Self::NewScratchThread,
    Self::Review,
    Self::Retry,
    Self::CancelSetup,
    Self::FindInThread,
    Self::Page(Page::Files),
    Self::PreviousTurn,
    Self::NextTurn,
    Self::ForkThread,
    Self::CopyThread,
    Self::CopyLink,
    Self::RenameThread,
    Self::PinThread,
    Self::SettleThread,
    Self::Page(Page::Snooze),
    Self::WakeThread,
    Self::MarkUnread,
    Self::ArchiveThread,
    Self::DeleteThread,
    Self::RemoveProject,
    Self::Page(Page::CopyOther),
    Self::OpenEditor,
    Self::Page(Page::Sources),
    Self::OpenPalette,
    Self::GoBack,
    Self::GoForward,
    Self::PreviousThread,
    Self::NextThread,
    Self::OpenInbox,
    Self::OpenAutomations,
    Self::OpenUsage,
    Self::OpenSettings,
    Self::OpenDocumentation,
    Self::OpenKeybindings,
    Self::CheckForUpdates,
    Self::Page(Page::Appearance),
    Self::Page(Page::Theme),
    Self::ActualSize,
    Self::ZoomIn,
    Self::ZoomOut,
    Self::ToggleDetails,
    Self::ToggleInspector,
    Self::ToggleTerminal,
    Self::ToggleSidebar,
    Self::Page(Page::Scope),
    Self::ToggleGrouping;
    Self::CopyThreadId,
    Self::CopyBranch,
    Self::CopyPath,
  ];

  fn act(
    self,
    thread: Option<ThreadId>,
    s: &mut State,
    tx: &mut Tx,
  ) -> Option<()> {
    match self {
      Self::ActualSize => s.preferences.text_size = TextSize::default(),
      Self::ArchiveThread
      | Self::DeleteThread
      | Self::PinThread
      | Self::SettleThread
      | Self::WakeThread => {
        let thread = thread?;

        s.triage(Bulk::of(self, s, thread)?, &[thread]);
      }
      Self::CancelSetup => {
        s.run(Command::CancelWorktree { thread: thread? });
      }
      Self::CheckForUpdates => {
        s.overlays.open(Modal::Settings(Pane::About));
        s.check(s.clock.now());
      }
      Self::CopyBranch
      | Self::CopyLink
      | Self::CopyPath
      | Self::CopyThread
      | Self::CopyThreadId => tx.copy(self.clip(thread, s)?),
      Self::FindInThread => {
        let searched = if let Some(drawer) = s.drawer()
          && tx.focus_within(terminals::KEY)
        {
          Searched::Terminal(drawer.active)
        } else if s.diffing() && tx.focus_within(inspector::KEY) {
          Searched::Diff
        } else {
          Searched::Thread
        };

        s.open_find(searched, tx);
      }
      Self::ForkThread => return s.fork(thread?, None).then_some(()),
      Self::GoBack => return s.travel(false).then_some(()),
      Self::GoForward => return s.travel(true).then_some(()),
      Self::MarkUnread => s.mark_unread(thread?),
      Self::NewScratchThread => {
        s.start_scratch();
        tx.focus_when_shown("composer", false);
      }
      Self::NewThread => {
        s.select(Selection::Project(s.project()?));
        tx.focus_when_shown("composer", false);
      }
      Self::NextThread => s.select(Selection::Thread(s.adjacent(true)?)),
      Self::NextTurn => minimap::jump(s, minimap::step(s, true)?, tx),
      Self::OpenAutomations => s.select(Selection::Automations),
      Self::OpenDocumentation => tx.open_url(DOCUMENTATION).ok()?,
      Self::OpenEditor => {
        s.editor()?.open(&Target::new(
          s.model.threads().get(&thread?)?.worktree.clone(),
        ));
      }
      Self::OpenInbox => s.select(Selection::Inbox),
      Self::OpenKeybindings => {
        s.overlays.open(Modal::Settings(Pane::Keybindings));
      }
      Self::OpenPalette => s.open_palette(None, tx),
      Self::OpenSettings => {
        s.overlays.open(Modal::Settings(Pane::General));
      }
      Self::OpenUsage => s.overlays.open(Modal::Usage(UsageView::default())),
      Self::Page(page) => s.open_palette(Some(page), tx),
      Self::PreviousThread => {
        s.select(Selection::Thread(s.adjacent(false)?));
      }
      Self::PreviousTurn => minimap::jump(s, minimap::step(s, false)?, tx),
      Self::RemoveProject => {
        let project = Self::removal(s)?;
        s.overlays.dialog =
          Some(Dialog::Confirm(Confirm::RemoveProject(project)));
      }
      Self::RenameThread => {
        let thread = thread?;

        let place = if tx.focus_within(&sidebar::row_key(thread)) {
          Place::Sidebar
        } else {
          Place::Header
        };

        s.rename(thread, place, tx);
      }
      Self::Retry => s.retry(thread?, s.failed(thread?)?),
      Self::Review => return s.attend().then_some(()),
      Self::ToggleDetails => s.toggle_details(),
      Self::ToggleGrouping => {
        s.preferences.grouping = s.preferences.grouping.toggle();
      }
      Self::ToggleInspector => s.inspect(),
      Self::ToggleSidebar => s.toggle_sidebar(),
      Self::ToggleTerminal => {
        if let Some(id) = s.toggle_terminal() {
          tx.focus_when_shown(format!("terminal-{id}"), false);
        }
      }
      Self::ZoomIn => {
        s.preferences.text_size = s.preferences.text_size.step(true)?;
      }
      Self::ZoomOut => {
        s.preferences.text_size = s.preferences.text_size.step(false)?;
      }
    }

    Some(())
  }

  pub(crate) fn available(self, thread: Option<ThreadId>, s: &State) -> bool {
    let data = thread.and_then(|thread| s.model.threads().get(&thread));

    match self {
      Self::ActualSize => s.preferences.text_size != TextSize::default(),
      Self::ArchiveThread | Self::DeleteThread => {
        thread.is_some_and(|thread| s.idle(thread))
      }
      Self::CheckForUpdates => s.releases.is_some(),
      Self::NewScratchThread
      | Self::OpenAutomations
      | Self::OpenDocumentation
      | Self::OpenInbox
      | Self::OpenKeybindings
      | Self::OpenSettings
      | Self::OpenUsage
      | Self::Page(
        Page::Appearance | Page::Projects | Page::Sources | Page::Theme,
      )
      | Self::ToggleGrouping
      | Self::ToggleSidebar => true,
      Self::CancelSetup => {
        data.is_some_and(|thread| thread.worktree_state.pending())
      }
      Self::CopyBranch => data.is_some_and(|thread| thread.branch.is_some()),
      Self::CopyLink
      | Self::CopyPath
      | Self::CopyThread
      | Self::CopyThreadId
      | Self::FindInThread
      | Self::Page(Page::CopyOther | Page::Files)
      | Self::ToggleDetails
      | Self::ToggleInspector
      | Self::ToggleTerminal => thread.is_some(),
      Self::ForkThread => {
        thread.is_some_and(|thread| s.model.forkable(thread).is_some())
      }
      Self::GoBack => s.history.peek(false).is_some(),
      Self::GoForward => s.history.peek(true).is_some(),
      Self::MarkUnread => thread.is_some_and(|thread| s.read(thread)),
      Self::NewThread => s.project().is_some(),
      Self::NextThread => s.adjacent(true).is_some(),
      Self::NextTurn => minimap::step(s, true).is_some(),
      Self::OpenEditor => thread.is_some() && s.editor().is_some(),
      Self::OpenPalette => s.overlays.palette.is_none(),
      Self::Page(Page::Scope) => !s.model.projects().is_empty(),
      Self::Page(Page::Snooze) => data
        .is_some_and(|thread| thread.is_open() && thread.snoozed().is_none()),
      Self::PinThread => data.is_some_and(Thread::is_open),
      Self::PreviousThread => s.adjacent(false).is_some(),
      Self::PreviousTurn => minimap::step(s, false).is_some(),
      Self::RemoveProject => Self::removal(s).is_some(),
      Self::Retry => thread.is_some_and(|thread| s.failed(thread).is_some()),
      Self::Review => s.projects().into_iter().any(|project| {
        s.threads(project)
          .into_iter()
          .any(|(_, status)| status == Status::NeedsYou)
      }),
      Self::RenameThread | Self::SettleThread => data.is_some(),
      Self::WakeThread => data.is_some_and(|thread| thread.snoozed().is_some()),
      Self::ZoomIn => s.preferences.text_size.step(true).is_some(),
      Self::ZoomOut => s.preferences.text_size.step(false).is_some(),
    }
  }

  pub(crate) fn blocked(self, s: &State) -> Option<&'static str> {
    (self == Self::ToggleDetails && !s.details_fit(s.frame))
      .then_some("Widen the window to show details")
  }

  fn clip(self, thread: Option<ThreadId>, s: &State) -> Option<String> {
    let thread = thread?;

    let data = s.model.threads().get(&thread);

    match self {
      Self::CopyBranch => data?.branch.clone(),
      Self::CopyLink => Some(Link::Thread(thread).to_string()),
      Self::CopyPath => Some(data?.worktree.to_string()),
      Self::CopyThread => Some(s.markdown(thread)),
      Self::CopyThreadId => Some(thread.to_string()),
      _ => None,
    }
  }

  pub(crate) fn detail(self, s: &State) -> Option<String> {
    if self != Self::CopyThread {
      return None;
    }

    Some(s.model.threads().get(&s.thread()?)?.title.clone())
  }

  pub(crate) fn id(self) -> &'static str {
    match self {
      Self::ActualSize => "actual-size",
      Self::ArchiveThread => "archive-thread",
      Self::CancelSetup => "cancel-worktree-setup",
      Self::CheckForUpdates => "check-for-updates",
      Self::CopyBranch => "copy-branch",
      Self::CopyLink => "copy-link",
      Self::CopyPath => "copy-path",
      Self::CopyThread => "copy-thread",
      Self::CopyThreadId => "copy-thread-id",
      Self::DeleteThread => "delete-thread",
      Self::FindInThread => "find-in-thread",
      Self::ForkThread => "fork-thread",
      Self::GoBack => "go-back",
      Self::GoForward => "go-forward",
      Self::MarkUnread => "mark-unread",
      Self::NewScratchThread => "new-thread-without-project",
      Self::NewThread => "new-thread",
      Self::NextThread => "next-thread",
      Self::NextTurn => "next-turn",
      Self::OpenAutomations => "open-scheduled-tasks",
      Self::OpenDocumentation => "open-documentation",
      Self::OpenEditor => "open-in-editor",
      Self::OpenInbox => "open-inbox",
      Self::OpenKeybindings => "open-keyboard-shortcuts",
      Self::OpenPalette => "search",
      Self::OpenSettings => "open-settings",
      Self::OpenUsage => "open-usage",
      Self::Page(Page::Appearance) => "change-appearance",
      Self::Page(Page::CopyOther) => "copy-other",
      Self::Page(Page::Files) => "go-to-file",
      Self::Page(Page::Projects) => "new-thread-in",
      Self::Page(Page::Scope) => "scope-sidebar",
      Self::Page(Page::Snooze) => "snooze-thread",
      Self::Page(Page::Sources) => "add-project",
      Self::Page(Page::Theme) => "change-theme",
      Self::PinThread => "pin-thread",
      Self::PreviousThread => "previous-thread",
      Self::PreviousTurn => "previous-turn",
      Self::RemoveProject => "remove-project",
      Self::RenameThread => "rename-thread",
      Self::Retry => "retry-failed-run",
      Self::Review => "go-to-what-needs-you",
      Self::SettleThread => "settle-thread",
      Self::ToggleDetails => "toggle-thread-details",
      Self::ToggleGrouping => "toggle-sidebar-grouping",
      Self::ToggleInspector => "toggle-diff-panel",
      Self::ToggleSidebar => "toggle-sidebar",
      Self::ToggleTerminal => "toggle-terminal",
      Self::WakeThread => "wake-thread",
      Self::ZoomIn => "zoom-in",
      Self::ZoomOut => "zoom-out",
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn menu(self) -> Option<(Menu, u8)> {
    match self {
      Self::ActualSize | Self::ZoomIn | Self::ZoomOut => Some((Menu::View, 6)),
      Self::ArchiveThread | Self::DeleteThread => Some((Menu::Thread, 4)),
      Self::CancelSetup
      | Self::CopyBranch
      | Self::CopyPath
      | Self::CopyThreadId => None,
      Self::CheckForUpdates => Some((Menu::App, 0)),
      Self::CopyLink
      | Self::CopyThread
      | Self::OpenEditor
      | Self::Page(Page::CopyOther) => Some((Menu::Thread, 3)),
      Self::FindInThread
      | Self::NextTurn
      | Self::Page(Page::Files)
      | Self::PreviousTurn => Some((Menu::Thread, 1)),
      Self::ForkThread | Self::Retry => Some((Menu::Thread, 0)),
      Self::NewScratchThread | Self::NewThread | Self::Page(Page::Projects) => {
        Some((Menu::File, 0))
      }
      Self::GoBack
      | Self::GoForward
      | Self::NextThread
      | Self::PreviousThread => Some((Menu::View, 3)),
      Self::MarkUnread
      | Self::Page(Page::Snooze)
      | Self::PinThread
      | Self::RenameThread
      | Self::SettleThread
      | Self::WakeThread => Some((Menu::Thread, 2)),
      Self::OpenAutomations
      | Self::OpenInbox
      | Self::OpenUsage
      | Self::Review => Some((Menu::View, 4)),
      Self::OpenDocumentation | Self::OpenKeybindings => Some((Menu::Help, 0)),
      Self::OpenPalette => Some((Menu::View, 2)),
      Self::OpenSettings => Some((Menu::App, 1)),
      Self::Page(Page::Appearance | Page::Theme) => Some((Menu::View, 5)),
      Self::Page(Page::Scope) | Self::ToggleGrouping | Self::ToggleSidebar => {
        Some((Menu::View, 0))
      }
      Self::Page(Page::Sources) => Some((Menu::File, 1)),
      Self::RemoveProject => Some((Menu::File, 2)),
      Self::ToggleDetails | Self::ToggleInspector | Self::ToggleTerminal => {
        Some((Menu::View, 1))
      }
    }
  }

  pub(crate) fn name(self, s: &State) -> String {
    let name = match self {
      Self::ArchiveThread | Self::PinThread | Self::SettleThread => s
        .thread()
        .and_then(|thread| Bulk::of(self, s, thread))
        .map(|bulk| bulk.title(Place::Header)),
      Self::NewThread => s
        .project()
        .and_then(|project| s.model.projects().get(&project))
        .map(|project| format!("New thread in {}", project.name)),
      Self::OpenEditor => s
        .editor()
        .map(|editor| format!("Open in {}", editor.name())),
      Self::RemoveProject => Self::removal(s)
        .and_then(|project| s.model.projects().get(&project))
        .map(|project| format!("Remove project {}", project.name)),
      Self::ToggleGrouping => Some(match s.preferences.grouping {
        Grouping::Flat => "Group sidebar threads by project".into(),
        Grouping::Project => "Ungroup sidebar threads".into(),
      }),
      _ => None,
    };

    name.unwrap_or_else(|| self.spec().title.into())
  }

  pub(crate) fn perform(
    self,
    thread: Option<ThreadId>,
    s: &mut State,
    tx: &mut Tx,
  ) -> bool {
    self.ready(thread, s) && self.act(thread, s, tx).is_some()
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn pick(self, s: &mut State, tx: &mut Tx) -> bool {
    s.reaches(self.spec().area) && self.perform(s.thread(), s, tx)
  }

  pub(crate) fn ready(self, thread: Option<ThreadId>, s: &State) -> bool {
    self.available(thread, s) && self.blocked(s).is_none()
  }

  fn removal(s: &State) -> Option<ProjectId> {
    match s.selection {
      Selection::Automations | Selection::Inbox => None,
      Selection::None | Selection::Project(_) | Selection::Thread(_) => {
        s.project().filter(|project| s.removable(*project))
      }
    }
  }

  pub(crate) fn spec(self) -> ActionSpec {
    match self {
      Self::ActualSize => {
        ActionSpec::new(Area::General, &glyph::SEARCH, "Actual size")
          .chords(const { &[Chord::command('0')] })
      }
      Self::ArchiveThread => {
        ActionSpec::new(Area::Threads, &glyph::ARCHIVE, "Archive thread")
      }
      Self::CancelSetup => {
        ActionSpec::new(Area::Threads, &glyph::CROSS, "Cancel worktree setup")
      }
      Self::CheckForUpdates => {
        ActionSpec::new(Area::General, &glyph::REFRESH, "Check for updates")
      }
      Self::CopyBranch => {
        ActionSpec::new(Area::Threads, &glyph::BRANCH, "Branch")
      }
      Self::CopyLink => {
        ActionSpec::new(Area::Threads, &glyph::LINK, "Copy link")
      }
      Self::CopyPath => ActionSpec::new(Area::Threads, &glyph::FOLDER, "Path"),
      Self::CopyThread => {
        ActionSpec::new(Area::Threads, &glyph::FILE, "Copy thread")
          .chords(const { &[Chord::command('c').shift()] })
      }
      Self::CopyThreadId => {
        ActionSpec::new(Area::Threads, &glyph::HASH, "Thread ID")
      }
      Self::DeleteThread => {
        ActionSpec::new(Area::Threads, &glyph::TRASH, "Delete thread")
      }
      Self::FindInThread => {
        ActionSpec::new(Area::Navigation, &glyph::SEARCH, "Find in thread")
          .chords(const { &[Chord::command('f')] })
      }
      Self::ForkThread => {
        ActionSpec::new(Area::Threads, &glyph::FORK, "Fork from last response")
      }
      Self::GoBack => {
        ActionSpec::new(Area::Navigation, &glyph::ARROW_LEFT, "Go back")
          .chords(const { &[Chord::command('[')] })
      }
      Self::GoForward => {
        ActionSpec::new(Area::Navigation, &glyph::ARROW_RIGHT, "Go forward")
          .chords(const { &[Chord::command(']')] })
      }
      Self::MarkUnread => {
        ActionSpec::new(Area::Threads, &glyph::MESSAGE, "Mark unread")
      }
      Self::NewScratchThread => ActionSpec::new(
        Area::Threads,
        &glyph::COMPOSE,
        "New thread without a project",
      )
      .chords(const { &[Chord::command('n').alt()] }),
      Self::NewThread => {
        ActionSpec::new(Area::Threads, &glyph::COMPOSE, "New thread")
          .chords(const { &[Chord::command('n'), Chord::command('n').shift()] })
      }
      Self::NextThread => {
        ActionSpec::new(Area::Navigation, &glyph::ARROW_DOWN, "Next thread")
          .chords(const { &[Chord::command(']').shift()] })
      }
      Self::NextTurn => {
        ActionSpec::new(Area::Navigation, &glyph::CHEVRON_DOWN, "Next turn")
      }
      Self::OpenAutomations => {
        ActionSpec::new(Area::General, &glyph::CLOCK, "Open scheduled tasks")
      }
      Self::OpenDocumentation => {
        ActionSpec::new(Area::General, &glyph::GLOBE, "Open documentation")
      }
      Self::OpenEditor => {
        ActionSpec::new(Area::Threads, &glyph::PENCIL, "Open in editor")
      }
      Self::OpenInbox => {
        ActionSpec::new(Area::Navigation, &glyph::INBOX, "Open inbox")
          .chords(const { &[Chord::command('i')] })
      }
      Self::OpenKeybindings => ActionSpec::new(
        Area::General,
        &glyph::KEYBOARD,
        "Open keyboard shortcuts",
      ),
      Self::OpenPalette => {
        ActionSpec::new(Area::General, &glyph::SEARCH, "Search")
          .chords(const { &[Chord::command('k')] })
      }
      Self::OpenSettings => {
        ActionSpec::new(Area::General, &glyph::SETTINGS, "Open settings")
          .chords(const { &[Chord::command(',')] })
      }
      Self::OpenUsage => {
        ActionSpec::new(Area::General, &glyph::CHART, "Open usage")
          .chords(const { &[Chord::command('u')] })
      }
      Self::Page(Page::Appearance) => {
        ActionSpec::new(Area::General, &glyph::MONITOR, "Change appearance")
          .chords(const { &[Chord::command('a').alt().shift()] })
      }
      Self::Page(Page::CopyOther) => {
        ActionSpec::new(Area::Threads, &glyph::COPY, "Copy other")
      }
      Self::Page(Page::Files) => {
        ActionSpec::new(Area::Navigation, &glyph::FILE, "Go to file")
          .chords(const { &[Chord::command('p')] })
      }
      Self::Page(Page::Projects) => {
        ActionSpec::new(Area::Threads, &glyph::COMPOSE, "New thread in...")
      }
      Self::Page(Page::Scope) => ActionSpec::new(
        Area::Navigation,
        &glyph::FILTER,
        "Scope sidebar to a project",
      ),
      Self::Page(Page::Snooze) => {
        ActionSpec::new(Area::Threads, &glyph::CLOCK, "Snooze thread")
      }
      Self::Page(Page::Sources) => {
        ActionSpec::new(Area::General, &glyph::FOLDER, "Add project")
          .chords(const { &[Chord::command('o')] })
      }
      Self::Page(Page::Theme) => {
        ActionSpec::new(Area::General, &glyph::PALETTE, "Change theme")
          .chords(const { &[Chord::command('a').alt()] })
      }
      Self::PinThread => {
        ActionSpec::new(Area::Threads, &glyph::PIN, "Pin thread")
          .chords(const { &[Chord::command('p').shift()] })
      }
      Self::PreviousThread => {
        ActionSpec::new(Area::Navigation, &glyph::ARROW_UP, "Previous thread")
          .chords(const { &[Chord::command('[').shift()] })
      }
      Self::PreviousTurn => {
        ActionSpec::new(Area::Navigation, &glyph::CHEVRON_UP, "Previous turn")
      }
      Self::RemoveProject => {
        ActionSpec::new(Area::Threads, &glyph::TRASH, "Remove project")
      }
      Self::RenameThread => {
        ActionSpec::new(Area::Threads, &glyph::PENCIL, "Rename thread")
          .chords(const { &[Chord::function(2)] })
      }
      Self::Retry => {
        ActionSpec::new(Area::Threads, &glyph::ARROW_UP, "Retry failed run")
          .chords(const { &[Chord::command('r')] })
      }
      Self::Review => {
        ActionSpec::new(Area::Navigation, &glyph::EYE, "Go to what needs you")
          .chords(const { &[Chord::command('a').shift()] })
      }
      Self::SettleThread => {
        ActionSpec::new(Area::Threads, &glyph::CHECK, "Settle thread")
          .chords(const { &[Chord::command('s').shift()] })
      }
      Self::ToggleDetails => ActionSpec::new(
        Area::Navigation,
        &glyph::DETAILS,
        "Toggle thread details",
      ),
      Self::ToggleGrouping => ActionSpec::new(
        Area::Navigation,
        &glyph::ROWS,
        "Toggle sidebar grouping",
      ),
      Self::ToggleInspector => {
        ActionSpec::new(Area::Navigation, &glyph::PANEL, "Toggle diff panel")
          .chords(const { &[Chord::command('d')] })
      }
      Self::ToggleSidebar => {
        ActionSpec::new(Area::Navigation, &glyph::SIDEBAR, "Toggle sidebar")
          .chords(const { &[Chord::command('b')] })
      }
      Self::ToggleTerminal => ActionSpec::new(
        Area::Navigation,
        &glyph::PANEL_BOTTOM,
        "Toggle terminal",
      )
      .chords(const { &[Chord::command('j')] }),
      Self::WakeThread => {
        ActionSpec::new(Area::Threads, &glyph::SUN, "Wake thread")
      }
      Self::ZoomIn => {
        ActionSpec::new(Area::General, &glyph::ZOOM_IN, "Zoom in")
          .chords(const { &[Chord::command('='), Chord::command('=').shift()] })
      }
      Self::ZoomOut => {
        ActionSpec::new(Area::General, &glyph::ZOOM_OUT, "Zoom out")
          .chords(const { &[Chord::command('-')] })
      }
    }
  }
}

#[cfg(not(target_arch = "wasm32"))]
impl FromStr for Action {
  type Err = Error;

  fn from_str(command: &str) -> Result<Self> {
    Self::ALL
      .into_iter()
      .find(|action| action.id() == command)
      .context(error::Command { command })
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

      assert_eq!(action.available(state.thread(), &state), expected);
    }

    case(Action::Page(Page::Appearance), true);
    case(Action::Page(Page::CopyOther), false);
    case(Action::CopyPath, false);
    case(Action::FindInThread, false);
    case(Action::NewThread, true);
    case(Action::OpenEditor, false);
  }

  #[test]
  fn clip() {
    #[track_caller]
    fn case(state: &State, action: Action, expected: Option<&str>) {
      assert_eq!(action.clip(state.thread(), state).as_deref(), expected);
    }

    let mut state = State::new();

    scene::demo(&mut state);

    let thread = state.thread().unwrap();

    case(
      &state,
      Action::CopyBranch,
      Some("mikage/port-sidebar-to-splitview"),
    );
    case(
      &state,
      Action::CopyPath,
      Some("/data/worktrees/port-sidebar-to-splitview"),
    );
    case(&state, Action::CopyThreadId, Some(&thread.to_string()));
    case(
      &state,
      Action::CopyLink,
      Some(&format!("mikage://threads/{thread}")),
    );
    case(&state, Action::ToggleSidebar, None);
  }

  #[test]
  fn name() {
    let mut state = State::new();

    scene::demo(&mut state);

    state.editors = vec![Editor::Zed];

    assert_eq!(Action::NewThread.name(&state), "New thread in mikage");

    assert_eq!(Action::OpenEditor.name(&state), "Open in Zed");

    assert_eq!(Action::PinThread.name(&state), "Pin thread");

    assert_eq!(
      Action::CopyThread.detail(&state).as_deref(),
      Some("Port sidebar to SplitView"),
    );

    state.editors.clear();

    assert_eq!(Action::OpenEditor.name(&state), "Open in editor");
  }
}

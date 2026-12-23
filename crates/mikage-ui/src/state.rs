use super::*;

const OFFLINE: &str = "Not connected to the mikage server.";

const REWIND_BUSY: &str =
  "Interrupt the current turn before reverting checkpoints.";

const STOP_TIMEOUT: i64 = 10_000;

const UNTITLED: &str = "Thread title cannot be empty.";

pub(crate) struct State {
  pub(crate) alerts: Vec<Alert>,
  pub(crate) asked: HashMap<ApprovalId, i64>,
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) attachments: Option<Attachments>,
  pub(crate) automation_draft: AutomationDraft,
  pub(crate) automation_filter: AutomationFilter,
  pub(crate) badge: u32,
  pub(crate) batch: Batch,
  pub(crate) behind: bool,
  pub(crate) branches: HashMap<ProjectId, Listing<Branches>>,
  pub(crate) builtins: Vec<HarnessInfo>,
  pub(crate) card: Card,
  pub(crate) checked: Option<i64>,
  pub(crate) chimes: Vec<Sound>,
  pub(crate) choices: Choices,
  pub(crate) cite: Option<String>,
  pub(crate) clock: WallClock,
  pub(crate) cloned: Vec<ProjectId>,
  pub(crate) connection: Connection,
  pub(crate) consent: Consent,
  pub(crate) context_hint: TooltipState,
  pub(crate) copied: Option<(String, i64)>,
  pub(crate) cursor: Option<ThreadId>,
  pub(crate) days: Slot<(mikage_protocol::Scope, SettingKey), TextEdit>,
  pub(crate) dialog: Option<Dialog>,
  pub(crate) diff: DiffPanel,
  pub(crate) dismissed: Option<String>,
  pub(crate) drafts: BTreeMap<DraftKey, Draft>,
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) drafts_saved: Option<(Utf8PathBuf, Drafts)>,
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) drafts_unsaved: Option<(Drafts, i64)>,
  pub(crate) drawers: HashMap<ThreadId, Drawer>,
  pub(crate) drop_ring: Visibility,
  pub(crate) editors: Vec<Editor>,
  pub(crate) ending: HashSet<SessionId>,
  pub(crate) error: Option<String>,
  pub(crate) expanded: HashSet<String>,
  pub(crate) file: FilePanel,
  pub(crate) files:
    HashMap<(ProjectId, Option<ThreadId>), Listing<Vec<String>>>,
  find: Option<Find>,
  pub(crate) folders: Option<Folders>,
  pub(crate) frame: Frame,
  pub(crate) front: Surface,
  pub(crate) gallery: Gallery,
  pub(crate) harnesses: Vec<HarnessInfo>,
  pub(crate) history: History,
  pub(crate) hold: Hold,
  pub(crate) install: Install,
  pub(crate) instance: Slot<HarnessName, Instance>,
  pub(crate) keymap: Keymap,
  pub(crate) keymap_problems: Vec<String>,
  pub(crate) keymap_saved: Option<(Utf8PathBuf, Keymap)>,
  pub(crate) launched: i64,
  pub(crate) link: Option<Link>,
  pub(crate) linked: Option<Linked>,
  pub(crate) machine: Option<Machine>,
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) menu: Option<(AppHandle<State>, MenuBar)>,
  pub(crate) minimap: Minimap,
  pub(crate) modal: Option<Modal>,
  pub(crate) mode: Mode,
  pub(crate) model: mikage_protocol::State,
  outcome: Option<Outcome>,
  pub(crate) palette: Option<CommandPalette>,
  pub(crate) pasted: Option<(String, i64)>,
  pub(crate) placement: Slot<ProjectId, Placement>,
  popover: Option<Popover>,
  pub(crate) preferences: Preferences,
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) preferences_saved: Option<(Utf8PathBuf, Preferences)>,
  pub(crate) provider: Option<HarnessName>,
  pub(crate) rebind: Option<Rebind>,
  pub(crate) recalled: Option<(ThreadId, usize)>,
  pub(crate) receiver: mpsc::Receiver<Message>,
  pub(crate) releases: Option<Arc<dyn Releases>>,
  pub(crate) renaming: Option<Rename>,
  pub(crate) resizing: Option<Divider>,
  sampled: Option<i64>,
  pub(crate) scrolled: Live<f32>,
  pub(crate) selection: Selection,
  pub(crate) sender: mpsc::Sender<Message>,
  pub(crate) settings_project: Option<ProjectId>,
  pub(crate) settled: Visibility,
  pub(crate) sides: HashMap<ThreadId, ThreadId>,
  pub(crate) skipped: HashSet<RunId>,
  pub(crate) slash: Highlight,
  pub(crate) snoozed: Visibility,
  pub(crate) sounds: HashMap<Sound, Player>,
  pub(crate) stopping: HashMap<RunId, i64>,
  pub(crate) streams: HashMap<RunId, Transcript>,
  pub(crate) tails: HashMap<ThreadId, Vec<String>>,
  pub(crate) terminal: Option<u32>,
  pub(crate) thumbnails: Thumbnails,
  pub(crate) timings: HashMap<RunId, Timing>,
  pub(crate) title: String,
  pub(crate) undo: Option<(Undo, i64)>,
  pub(crate) uninstalled: Visibility,
  pub(crate) updates: Updates,
  pub(crate) version: Version,
  pub(crate) viewing: HashSet<RunId>,
  pub(crate) waker: Option<Waker>,
  pub(crate) window: WindowFocus,
}

impl State {
  pub(crate) const COPIED: i64 = 1_000;

  const DAY: i64 = 86_400_000;

  #[cfg(not(target_arch = "wasm32"))]
  const DEBOUNCE: i64 = 300;

  const HINT: WakeKey = WakeKey::new(2);

  const HOLD: WakeKey = WakeKey::new(3);

  pub(crate) const NAME: &str = "mikage";

  const PASTED: i64 = 8_000;

  const PLAYBACK: Duration = Duration::from_millis(33);

  const SAMPLE: WakeKey = WakeKey::new(1);

  const SAMPLE_INTERVAL: i64 = 2_000;

  const SHOWN: usize = 4;

  pub(crate) fn accept_suggestion(&mut self) -> bool {
    let Some((_, prompt)) = self.suggestion() else {
      return false;
    };

    let text = TextEdit::new(prompt);

    self.composed_mut().text = text;

    true
  }

  pub(crate) fn action(&self, run: RunId) -> Option<&str> {
    let data = self.model.runs().get(&run)?;

    self
      .streams
      .get(&run)
      .unwrap_or(&data.transcript)
      .items()
      .iter()
      .rev()
      .find_map(|item| match item {
        Item::ToolCall { title, .. } => Some(title.as_str()),
        Item::Compaction { .. }
        | Item::Message { .. }
        | Item::Plan { .. }
        | Item::Retry(_)
        | Item::Thought { .. } => None,
      })
  }

  pub(crate) fn activate_terminal(&mut self, id: u32) {
    if let Some(drawer) = self.drawer_mut() {
      drawer.activate(id);
    }
  }

  pub(crate) fn active(&self) -> HarnessName {
    self
      .locked()
      .or(self.choices().harness())
      .cloned()
      .unwrap_or_else(|| self.model.settings().harness(self.project()))
  }

  pub(crate) fn active_at(&self, thread: ThreadId) -> i64 {
    self.model.active_at(thread).unwrap_or_default()
  }

  pub(crate) fn add_mcp_server(&mut self) {
    self.modal = Some(Modal::Settings(Pane::Tools));

    self.dialog = Some(Dialog::McpServer(McpForm::default()));
  }

  pub(crate) fn add_next(&mut self) {
    let Some(Dialog::AddProvider(adding)) = &mut self.dialog else {
      return;
    };

    let Some(changes) = adding.next(&self.builtins, &self.harnesses) else {
      return;
    };

    let command = Command::ConfigureSettings {
      changes: changes.clone(),
    };

    if self.configure_settings(changes) {
      self.sent(command);
    }
  }

  pub(crate) fn add_provider(&mut self) {
    self.modal = Some(Modal::Settings(Pane::Providers));

    self.dialog = Some(Dialog::AddProvider(AddProvider {
      base: self
        .builtins
        .iter()
        .find(|info| {
          info.name.to_string() == mikage_protocol::Settings::HARNESS
        })
        .or_else(|| self.builtins.first())
        .map(|info| info.name.clone()),
      ..AddProvider::default()
    }));
  }

  pub(crate) fn adding_mut(&mut self) -> &mut AddProvider {
    if !matches!(self.dialog, Some(Dialog::AddProvider(_))) {
      self.dialog = Some(Dialog::AddProvider(AddProvider::default()));
    }

    match &mut self.dialog {
      Some(Dialog::AddProvider(adding)) => adding,
      _ => unreachable!("the dialog was just set"),
    }
  }

  pub(crate) fn address(&self) -> String {
    if let Some(remote) = self.connection.remote() {
      return remote.address();
    }

    #[cfg(not(target_arch = "wasm32"))]
    return mikage_client::address()
      .map_or_default(|address| address.to_string());

    #[cfg(target_arch = "wasm32")]
    return String::new();
  }

  pub(crate) fn adjacent(&self, forward: bool) -> Option<ThreadId> {
    let threads = self.row_threads();

    let Some(index) = self
      .thread()
      .and_then(|open| threads.iter().position(|thread| *thread == open))
    else {
      return if forward {
        threads.first().copied()
      } else {
        threads.last().copied()
      };
    };

    let len = threads.len();

    let step = if forward { 1 } else { len - 1 };

    (len > 1).then(|| threads[(index + step) % len])
  }

  pub(crate) fn advance(&mut self, forward: bool) {
    let waiting = self.waiting();

    let index = waiting
      .iter()
      .position(|thread| Some(*thread) == self.cursor)
      .unwrap_or_default();

    let next = if forward {
      index + 1
    } else {
      index.saturating_sub(1)
    };

    self.cursor = waiting.get(next).copied().or(self.cursor);
  }

  pub(crate) fn advertises(&self, name: &str) -> bool {
    self
      .commands()
      .unwrap_or_default()
      .iter()
      .any(|command| command.name == name)
  }

  fn after(&self, thread: ThreadId, leaving: &[ThreadId]) -> Selection {
    let threads = self.row_threads();

    let stays = |row: &&ThreadId| !leaving.contains(row);

    let next = match threads.iter().position(|row| *row == thread) {
      Some(index) => threads[index + 1..]
        .iter()
        .find(stays)
        .or_else(|| threads[..index].iter().rev().find(stays)),
      None => threads.iter().find(stays),
    };

    match (next, self.model.threads().get(&thread)) {
      (Some(next), _) => Selection::Thread(*next),
      (None, Some(thread)) => Selection::Project(thread.project),
      (None, None) => Selection::None,
    }
  }

  fn answering(&self) -> Option<ApprovalId> {
    self
      .question()
      .filter(|(_, approval)| approval.input && self.editing().is_none())
      .map(|(id, _)| id)
  }

  pub(crate) fn approval(&self) -> Option<ApprovalId> {
    self
      .pending(self.attended()?)
      .filter(|(_, approval)| !Self::asks(approval))
      .map(|(id, _)| id)
  }

  fn asker(&self, approval: ApprovalId) -> DraftKey {
    self
      .model
      .approvals()
      .get(&approval)
      .and_then(|approval| self.model.sessions().get(&approval.session))
      .map_or(DraftKey::Hero, |session| DraftKey::Thread(session.thread))
  }

  pub(crate) fn asks(approval: &Approval) -> bool {
    approval.input
      || (!approval.options.is_empty()
        && approval
          .options
          .iter()
          .all(|option| option.kind == ApprovalOptionKind::Other))
  }

  fn asks_to_commit(&self, thread: ThreadId) -> bool {
    let Some(data) = self.model.threads().get(&thread) else {
      return false;
    };

    match self.branches.get(&data.project).and_then(Listing::ready) {
      Some(_) => self.on_default(thread),
      None => self.model.in_checkout(thread) && data.branch.is_some(),
    }
  }

  pub(crate) fn attach(
    &mut self,
    attachments: impl IntoIterator<Item = Attachment>,
  ) {
    let staged = &mut self.composed_mut().attachments;

    for attachment in attachments {
      if !staged.contains(&attachment) {
        staged.push(attachment);
      }
    }
  }

  pub(crate) fn attach_paths(&mut self, paths: &[PathBuf]) {
    for attachment in paths
      .iter()
      .filter_map(|path| path.to_str()?.parse::<Attachment>().ok())
    {
      #[cfg(not(target_arch = "wasm32"))]
      let attachment = self.shrink(attachment);

      self.take(attachment);
    }
  }

  fn attached(&mut self, result: FileDialogFilesResult) {
    match result {
      Ok(Some(paths)) => self.attach_paths(&paths),
      Ok(None) => {}
      Err(error) => self.error = Some(error.to_string()),
    }
  }

  pub(crate) fn attend(&mut self) -> bool {
    let next = self.projects().into_iter().find_map(|project| {
      self
        .threads(project)
        .into_iter()
        .find(|(thread, status)| {
          *status == Status::NeedsYou && self.thread() != Some(*thread)
        })
        .map(|(thread, _)| thread)
    });

    next.is_some_and(|thread| {
      self.select(Selection::Thread(thread));
      true
    })
  }

  pub(crate) fn attended(&self) -> Option<ThreadId> {
    match self.selection {
      Selection::Automations | Selection::None | Selection::Project(_) => None,
      Selection::Inbox => self.cursor,
      Selection::Thread(thread) => Some(thread),
    }
  }

  pub(crate) fn attention(&self) -> u32 {
    let count = self
      .model
      .threads()
      .keys()
      .filter(|thread| self.pending(**thread).is_some())
      .count();

    u32::try_from(count).unwrap_or(u32::MAX)
  }

  pub(crate) fn automation_project(&mut self, project: Option<ProjectId>) {
    self.automation_draft.destination =
      project.map_or(Destination::Scratch, Destination::Project);

    if project.is_none() && self.model.scratch().is_none() {
      self.request(Request::Scratch { select: false });
    }
  }

  pub(crate) fn bind(&mut self, action: Action, binding: Binding) {
    self.rebind =
      self
        .keymap
        .holder(action, binding)
        .map(|holder| Rebind::Conflict {
          action,
          binding,
          holder,
        });

    if self.rebind.is_none() {
      self.keymap.set(action, binding);
    }
  }

  pub(crate) fn board(&self, now: i64) -> Vec<(Lane, ThreadId, Status)> {
    let mut board = self
      .model
      .threads()
      .keys()
      .rev()
      .filter(|thread| {
        self
          .model
          .threads()
          .get(thread)
          .and_then(Shelf::of)
          .is_some_and(|shelf| shelf != Shelf::Snoozed)
      })
      .filter_map(|thread| {
        let status = Status::of_thread(self, *thread);
        let lane = Lane::of(status)?;
        (lane != Lane::Recent || inbox::fresh(self, *thread, now))
          .then_some((lane, *thread, status))
      })
      .collect::<Vec<(Lane, ThreadId, Status)>>();

    board.sort_by_key(|(lane, ..)| lane.rank());

    board
  }

  pub(crate) fn branch_off(&mut self, thread: ThreadId) {
    let Some(thread) = self.model.threads().get(&thread) else {
      return;
    };

    let (project, branch) = (thread.project, thread.branch.clone());

    self.select(Selection::Project(project));

    if let Some(branch) = branch {
      self
        .placement
        .set(project, Placement::Worktree { base: Some(branch) });
    }
  }

  pub(crate) fn branch_picker(&self) -> Option<&BranchPicker> {
    match self.popover() {
      Some(Popover::Branches(picker)) => Some(picker),
      Some(
        Popover::Git
        | Popover::Permissions
        | Popover::Picker(_)
        | Popover::Placement,
      )
      | None => None,
    }
  }

  pub(crate) fn branch_picker_mut(&mut self) -> Option<&mut BranchPicker> {
    match self.popover_mut() {
      Some(Popover::Branches(picker)) => Some(picker),
      Some(
        Popover::Git
        | Popover::Permissions
        | Popover::Picker(_)
        | Popover::Placement,
      )
      | None => None,
    }
  }

  fn branch_picker_of(
    &mut self,
    thread: ThreadId,
  ) -> Option<&mut BranchPicker> {
    self
      .branch_picker_mut()
      .filter(|picker| picker.thread == thread)
  }

  pub(crate) fn browse(tx: &mut Tx) {
    tx.open_folder(FileDialogOptions::default(), |s: &mut State, result, _| {
      s.browsed(result);
    });
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn browse_themes(tx: &mut Tx) {
    tx.open_file(
      FileDialogOptions::default().filter("Themes", &["json"]),
      |s: &mut State, result, _| s.browsed_theme(result),
    );
  }

  fn browsed(&mut self, result: FileDialogResult) {
    match result {
      Ok(Some(path)) => {
        if let Ok(root) = Utf8PathBuf::try_from(path) {
          self.run(Command::OpenProject { root });
        }
      }
      Ok(None) => {}
      Err(error) => self.error = Some(error.to_string()),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn browsed_theme(&mut self, result: FileDialogResult) {
    let path = match result {
      Ok(path) => path.and_then(|path| Utf8PathBuf::try_from(path).ok()),
      Err(error) => {
        self.error = Some(error.to_string());
        return;
      }
    };

    if let Some(path) = path
      && let Some((settings, _)) = &self.preferences_saved
      && let Err(error) =
        self.gallery.add(&settings.with_file_name("themes"), &path)
    {
      self.error = Some(error.to_string());
    }
  }

  pub(crate) fn browsing(
    &self,
    picker: &Picker,
  ) -> (HarnessName, &[ConfigOption], BTreeMap<String, String>) {
    let tab = self.tab(picker);

    if self.unready(&tab).is_some() {
      return (tab, &[], BTreeMap::new());
    }

    if tab == self.active() {
      let (options, config) = self.options();
      return (tab, options, config);
    }

    let config = self.model.settings().config(self.project(), &tab);

    (tab.clone(), self.catalog(&tab), config)
  }

  pub(crate) fn bulk(
    &mut self,
    bulk: Bulk,
    threads: &[ThreadId],
    until: Option<Timestamp>,
  ) {
    let targets = bulk.targets(self, threads, until);

    let commands = targets
      .iter()
      .map(|thread| bulk.command(*thread, until))
      .collect::<Vec<Command>>();

    if targets.is_empty()
      || !commands.iter().all(|command| self.run(command.clone()))
    {
      return;
    }

    if let Some(undo) = bulk.undo(self, &targets) {
      self.undo = Some((undo, unix_ms()));
    }

    self.outcome = Some(Outcome::new(bulk, commands));

    if threads.iter().any(|thread| self.batch.contains(*thread)) {
      self.batch.clear();
    }

    if bulk.leaves() {
      self.leave(&targets);
    }
  }

  pub(crate) fn cancel_comment(&mut self, tx: &mut Tx) {
    let Some(thread) = self.thread() else {
      return;
    };

    self.review_mut(thread).writing = None;

    self.settle_review();

    if let Some(surface) = self.surface() {
      tx.focus(surface.key(), false);
    }
  }

  pub(crate) fn cancel_edit(&mut self) {
    let edit = self
      .editing()
      .and_then(|run| self.drafts.remove(&DraftKey::Queued(run)));

    if let Some(edit) = edit {
      self.composed_mut().text.focused |= edit.text.focused;
    }
  }

  pub(crate) fn catalog(&self, harness: &HarnessName) -> &[ConfigOption] {
    self
      .model
      .sessions()
      .values()
      .rev()
      .find(|session| {
        session.harness == *harness && !session.options.is_empty()
      })
      .map(|session| session.options.as_slice())
      .or_else(|| {
        self
          .model
          .harnesses()
          .get(harness)
          .map(|probe| probe.options.as_slice())
      })
      .unwrap_or_default()
  }

  pub(crate) fn changed(&self, path: &str) -> Option<Target> {
    let worktree = &self.model.threads().get(&self.thread()?)?.worktree;

    Some(Target::new(worktree.join(path)).root(Some(worktree.clone())))
  }

  pub(crate) fn check(&mut self, now: i64) {
    let Some(releases) = self.releases.clone() else {
      return;
    };

    if self.updates == Updates::Checking {
      return;
    }

    self.preferences.update_checked = Some(now);
    self.updates = Updates::Checking;

    releases.latest(self.outbox());
  }

  fn choices(&self) -> &Choices {
    if self.selection == Selection::Automations {
      &self.automation_draft.choices
    } else {
      &self.choices
    }
  }

  fn choices_mut(&mut self) -> &mut Choices {
    if self.selection == Selection::Automations {
      &mut self.automation_draft.choices
    } else {
      &mut self.choices
    }
  }

  pub(crate) fn choose(&mut self, entry: Entry, tx: &mut Tx) {
    let palette = self.palette.take();

    match entry {
      Entry::Action(action) => {
        action.perform(self.thread(), self, tx);
      }
      Entry::Appearance(appearance) => self.preferences.appearance = appearance,
      Entry::Create => {
        if let Some(project) = self.project()
          && let Some(palette) = palette
        {
          self.select(Selection::Project(project));
          self.prefill(palette.query.text.trim());
          tx.focus_when_shown("composer", false);
        }
      }
      Entry::CustomSnooze => {
        if let Some(thread) = self.thread() {
          self.snooze_custom(vec![thread], tx);
        }
      }
      Entry::File(path) => self.open_file(path, None),
      Entry::Message(mention) => {
        self.select(Selection::Thread(mention.thread));

        if let Some(palette) = palette {
          self.find_text(Searched::Thread, palette.query.text.trim());

          let hit = self
            .hits()
            .into_iter()
            .find(|hit| hit.spot.site == mention.site);

          self.open_find(Searched::Thread, tx);
          self.reveal(hit, tx);
        }
      }
      Entry::Project(project) => {
        self.select(Selection::Project(project));
        tx.focus_when_shown("composer", false);
      }
      Entry::Scratch => {
        self.start_scratch();
        tx.focus_when_shown("composer", false);
      }
      Entry::Scope(project) => self.scope_sidebar(project),
      Entry::Setting(pane) => self.modal = Some(Modal::Settings(pane)),
      Entry::Snooze(until) => {
        if let Some(thread) = self.thread() {
          self.bulk(Bulk::Snooze, &[thread], Some(until));
        }
      }
      Entry::Source(source) => source.open(self, tx),
      Entry::Theme(id, tone) => self.choose_theme(&id, tone),
      Entry::Thread(thread, _) => {
        self.select(Selection::Thread(thread));
        tx.focus_when_shown("composer", false);
      }
    }
  }

  pub(crate) fn choose_attachments(tx: &mut Tx) {
    tx.open_files(FileDialogOptions::default(), |s: &mut State, result, _| {
      s.attached(result);
    });
  }

  pub(crate) fn choose_branch(&mut self, choice: BranchChoice, tx: &mut Tx) {
    let Some(picker) = self.branch_picker() else {
      return;
    };

    let thread = picker.thread;

    if !picker.phase.editable() {
      return;
    }

    let command = match choice {
      BranchChoice::Create(branch) => Command::CreateBranch { branch, thread },
      BranchChoice::Current(_) => {
        self.popover = None;
        return;
      }
      BranchChoice::Exists(_) | BranchChoice::Occupied(_) => return,
      BranchChoice::Name => {
        if let Some(picker) = self.branch_picker_mut() {
          picker.intent = BranchIntent::Create;
        }

        tx.focus_when_shown(BranchPicker::FIELD, false);

        return;
      }
      BranchChoice::Switch(branch) => Command::SwitchBranch { branch, thread },
    };

    if self.switch_blocked(thread).is_none()
      && self.run(command.clone())
      && let Some(picker) = self.branch_picker_mut()
    {
      picker.phase = FormPhase::Sent(command);
    }
  }

  pub(crate) fn choose_location(tx: &mut Tx) {
    tx.open_folder(FileDialogOptions::default(), |s: &mut State, result, _| {
      match result {
        Ok(Some(path)) => {
          if let Ok(path) = Utf8PathBuf::try_from(path)
            && let Some(Dialog::AddProject(form)) = &mut s.dialog
          {
            form.relocate(path.as_str());
          }
        }
        Ok(None) => {}
        Err(error) => s.error = Some(error.to_string()),
      }
    });
  }

  pub(crate) fn choose_model(
    &mut self,
    harness: HarnessName,
    option: String,
    value: String,
  ) -> bool {
    if self.locked().is_none() && self.active() != harness {
      self.choices_mut().choose(harness);
    }

    self.configure(option, value)
  }

  pub(crate) fn choose_theme(&mut self, id: &str, tone: Option<Tone>) {
    let Some(skin) = self.gallery.skin(id) else {
      return;
    };

    for look in &skin.looks {
      if tone.is_none_or(|tone| tone == look.palette.tone) {
        *self.preferences.theme_mut(look.palette.tone) = id.into();
      }
    }
  }

  pub(crate) fn clearable(&self) -> bool {
    let started = self
      .thread()
      .is_some_and(|thread| !self.model.conversation(thread).is_empty());

    started && self.answering().is_none() && self.editing().is_none()
  }

  pub(crate) fn close_find(&mut self, tx: &mut Tx) {
    if let Some(Searched::Terminal(id)) = self.find().map(|find| find.searched)
      && tx.focus_within(terminals::KEY)
    {
      terminals::focus(tx, id);
    }

    self.find = None;
  }

  pub(crate) fn close_panel(&mut self) {
    if !self.close_side_chat() {
      self.preferences.inspector = Visibility::Hidden;
    }
  }

  pub(crate) fn close_popover(&mut self) {
    self.popover = None;
  }

  pub(crate) fn close_side_chat(&mut self) -> bool {
    self
      .thread()
      .is_some_and(|thread| self.sides.remove(&thread).is_some())
  }

  pub(crate) fn close_surface(&mut self, surface: Surface) {
    match surface {
      Surface::Diff => self.diff.tab = Visibility::Hidden,
      Surface::File => self.file.close(),
    }
  }

  pub(crate) fn close_terminal(&mut self, id: u32) -> Option<u32> {
    let thread = self.thread()?;

    if self.terminal_mut(id)?.busy() {
      self.dialog =
        Some(Dialog::Confirm(Confirm::CloseTerminal { id, thread }));
      return None;
    }

    self.end_terminal(id)
  }

  pub(crate) fn close_viewer(&mut self) {
    if let Some(Modal::Viewer(mut viewer)) = self.modal.take() {
      viewer.stop();
    }

    self.thumbnails.release();
  }

  pub(crate) fn commands(&self) -> Option<&[SlashCommand]> {
    let thread = self.thread();

    let harness = self.active();

    self
      .model
      .sessions()
      .values()
      .rev()
      .find(|session| {
        !session.commands.is_empty()
          && match thread {
            Some(id) => session.thread == id,
            None => session.harness == harness,
          }
      })
      .map(|session| session.commands.as_slice())
  }

  pub(crate) fn comment_on(&mut self, lines: LineRange, tx: &mut Tx) {
    let Some(thread) = self.thread() else {
      return;
    };

    let quote = match self.surface() {
      Some(Surface::Diff) => self
        .diff
        .shown
        .filter(|(shown, _)| *shown == thread)
        .and_then(|(_, scope)| {
          Quote::new(
            self.diff.state.files().get(lines.file)?,
            lines,
            self.diff.state.mode(),
            Some(scope),
          )
        }),
      Some(Surface::File) => self.viewed().and_then(|file| {
        Quote::new(
          file.state.files().get(lines.file)?,
          lines,
          file.state.mode(),
          None,
        )
      }),
      None => None,
    };

    if let Some(quote) = quote
      && !self.review(thread).busy()
    {
      self.review_mut(thread).writing = Some(CommentBox::new(quote));
    }

    self.resume_comment(tx);
  }

  pub(crate) fn commit(&mut self, publish: Publish) {
    if self.commit_dialog().is_some() {
      self.submit_commit(publish);

      return;
    }

    let Some(thread) = self.thread() else {
      return;
    };

    let branch = self
      .model
      .threads()
      .get(&thread)
      .and_then(|thread| thread.branch.clone());

    if publish != Publish::PullRequest
      && self.asks_to_commit(thread)
      && let Some(branch) = branch
    {
      self.dialog = Some(Dialog::Confirm(Confirm::Commit {
        branch,
        publish,
        thread,
      }));

      return;
    }

    let branch = branch.filter(|_| self.model.in_checkout(thread));

    self.send_commit(branch, None, None, publish, thread);
  }

  pub(crate) fn commit_dialog(&self) -> Option<&CommitDialog> {
    let Some(Dialog::Commit(dialog)) = &self.dialog else {
      return None;
    };

    Some(dialog)
  }

  pub(crate) fn commit_dialog_mut(&mut self) -> Option<&mut CommitDialog> {
    let Some(Dialog::Commit(dialog)) = &mut self.dialog else {
      return None;
    };

    Some(dialog)
  }

  fn commit_dialog_of(
    &mut self,
    thread: ThreadId,
  ) -> Option<&mut CommitDialog> {
    self
      .commit_dialog_mut()
      .filter(|dialog| dialog.thread == thread)
  }

  pub(crate) fn commit_rename(&mut self) {
    let Some(Rename { thread, title, .. }) = self.renaming.take() else {
      return;
    };

    let title = title.text.trim().to_owned();

    if title.is_empty() {
      self.error = Some(UNTITLED.into());
      return;
    }

    if self
      .model
      .threads()
      .get(&thread)
      .is_some_and(|thread| thread.title == title)
    {
      return;
    }

    self.run(Command::RenameThread { thread, title });
  }

  pub(crate) fn compare(&mut self, options: DiffOptions) {
    self.diff.options = options;

    self.refresh();
  }

  pub(crate) fn complete(&mut self, index: usize, tx: &mut Tx) -> bool {
    let text = &self.composed().text.text;

    let completed = match self
      .completions()
      .and_then(|completions| completions.get(index).copied())
    {
      Some(Completion::Builtin(builtin)) if !builtin.waits() => {
        tx.focus("composer", false);
        builtin.run("", self, tx);
        return true;
      }
      Some(completion @ (Completion::Builtin(_) | Completion::Command(_))) => {
        format!("/{} ", completion.name())
      }
      Some(Completion::File(path)) => {
        let query = self.mention().map_or(0, str::len);
        format!("{}@{path} ", &text[..text.len() - query - 1])
      }
      None => return false,
    };

    self.composed_mut().text = TextEdit::new(completed);
    self.slash = Highlight::default();

    tx.focus("composer", false);

    true
  }

  pub(crate) fn completions(&self) -> Option<Vec<Completion<'_>>> {
    if self.dismissed.as_deref() == Some(self.composed().text.text.as_str()) {
      return None;
    }

    if let Some(query) = self.mention() {
      let files = self
        .scope()
        .and_then(|scope| self.files.get(&scope))
        .and_then(Listing::ready)
        .map_or_default(Vec::as_slice);

      return Some(
        matching(files, query)
          .into_iter()
          .map(Completion::File)
          .collect(),
      );
    }

    let query = self.composed().text.text.strip_prefix('/')?;

    if query.contains(char::is_whitespace) {
      return None;
    }

    let commands = self.commands().unwrap_or_default();

    let fold = rune_kit::search::Fold::default();

    let mut completions = Builtin::ALL
      .into_iter()
      .filter(|builtin| builtin.available(self))
      .map(Completion::Builtin)
      .chain(
        commands
          .iter()
          .filter(|command| !Builtin::hides(command, self))
          .map(Completion::Command),
      )
      .filter(|completion| {
        completion.name().starts_with(query)
          || !fold.find(completion.name(), query).is_empty()
      })
      .collect::<Vec<Completion>>();

    if commands.is_empty() && completions.is_empty() {
      return None;
    }

    completions.sort_by_key(|completion| !completion.name().starts_with(query));

    Some(completions)
  }

  fn composable(&self) -> bool {
    let shown = match self.selection {
      Selection::Automations | Selection::Inbox => false,
      Selection::None | Selection::Project(_) => self.hero().is_some(),
      Selection::Thread(_) => true,
    };

    shown && self.front() == Layer::Page
  }

  pub(crate) fn compose(&mut self, text: &str) -> bool {
    if !self.composable() || text.trim().is_empty() {
      return false;
    }

    self.composed_mut().text.insert(text);

    true
  }

  pub(crate) fn composed(&self) -> &Draft {
    self
      .drafts
      .get(&self.draft_key())
      .unwrap_or_else(|| Draft::empty())
  }

  pub(crate) fn composed_mut(&mut self) -> &mut Draft {
    self.drafts.entry(self.draft_key()).or_default()
  }

  pub(crate) fn configure(&mut self, option: String, value: String) -> bool {
    let Some(thread) = self.thread() else {
      let harness = self.active();
      self.choices_mut().configure(harness, option, value);
      return true;
    };

    self.run(Command::Configure {
      option,
      thread,
      value,
    })
  }

  pub(crate) fn configure_settings(
    &mut self,
    changes: Vec<mikage_protocol::Change>,
  ) -> bool {
    let defaults = changes.iter().any(|change| {
      matches!(change.key, SettingKey::Harness | SettingKey::Option { .. })
    });

    let sent = self.run(Command::ConfigureSettings { changes });

    if sent && defaults {
      *self.choices_mut() = Choices::default();
    }

    sent
  }

  pub(crate) fn confirm(&mut self, confirm: Confirm, tx: &mut Tx) {
    self.dialog = None;

    match confirm {
      Confirm::CloseTerminal { id, .. } => {
        if let Some(id) = self.end_terminal(id) {
          terminals::focus(tx, id);
        }
      }
      Confirm::Commit {
        branch,
        publish,
        thread,
      } => self.send_commit(Some(branch), None, None, publish, thread),
      Confirm::DeleteThreads(threads) => {
        self.bulk(Bulk::Delete, &threads, None);
      }
      Confirm::McpServer(server) => {
        let changes = self
          .model
          .settings()
          .values(mikage_protocol::Scope::Global)
          .filter(|(key, _)| key.server() == Some(&server))
          .map(|(key, _)| mikage_protocol::Change {
            key: key.clone(),
            scope: mikage_protocol::Scope::Global,
            value: None,
          })
          .collect();

        self.configure_settings(changes);
      }
      Confirm::Provider { action, harness } => {
        self.confirm_provider(action, &harness);
      }
      Confirm::Push { branch, thread } => {
        self.run(Command::Push {
          branch: Some(branch),
          thread,
        });
      }
      Confirm::RemoveProject(project) => {
        self.run(Command::RemoveProject {
          force: true,
          project,
        });
      }
    }
  }

  fn confirm_provider(
    &mut self,
    action: ProviderAction,
    harness: &HarnessName,
  ) {
    let settings = self.model.settings();

    let scopes = match action {
      ProviderAction::Remove => std::iter::once(mikage_protocol::Scope::Global)
        .chain(
          self
            .model
            .projects()
            .keys()
            .map(|project| mikage_protocol::Scope::Project(*project)),
        )
        .collect::<Vec<mikage_protocol::Scope>>(),
      ProviderAction::Reset => vec![mikage_protocol::Scope::Global],
    };

    let changes = scopes
      .into_iter()
      .flat_map(|scope| {
        settings
          .values(scope)
          .filter(|(key, _)| key.harness() == Some(harness))
          .filter(|(key, _)| {
            action == ProviderAction::Remove
              || !matches!(key, SettingKey::Option { .. })
          })
          .map(move |(key, _)| mikage_protocol::Change {
            key: key.clone(),
            scope,
            value: None,
          })
      })
      .collect::<Vec<mikage_protocol::Change>>();

    self.instance.clear();

    if action == ProviderAction::Remove {
      self.provider = None;
    }

    self.configure_settings(changes);
  }

  pub(crate) fn copied(&self, key: &str, now: i64) -> bool {
    self
      .copied
      .as_ref()
      .is_some_and(|(copied, at)| copied == key && now - at < Self::COPIED)
  }

  pub(crate) fn copy_terminal(&mut self, id: u32, tx: &mut Tx) -> bool {
    let Some(text) = self
      .terminal_mut(id)
      .and_then(|terminal| terminal.selected())
    else {
      return false;
    };

    tx.copy(text);

    true
  }

  fn deleted(&mut self, thread: ThreadId, project: ProjectId) {
    self.drafts.remove(&DraftKey::Thread(thread));
    self.drawers.remove(&thread);

    self
      .sides
      .retain(|source, side| *source != thread && *side != thread);

    if self.selection != Selection::Thread(thread) {
      return;
    }

    let next = self
      .roots(Shelf::Active)
      .into_iter()
      .filter(|root| self.model.threads()[root].project == project)
      .max();

    self.select(next.map_or(Selection::Project(project), Selection::Thread));
  }

  fn deliver_link(&mut self) -> bool {
    if !matches!(self.connection, Connection::Live(_)) {
      return false;
    }

    let Some(link) = self.link.take() else {
      return false;
    };

    let selection = match &link {
      Link::New {
        project: Some(name),
        ..
      } => self
        .projects()
        .into_iter()
        .find(|project| self.model.projects()[project].name == *name)
        .map(Selection::Project)
        .ok_or_else(|| format!("mikage has no project named `{name}`")),
      Link::New { project: None, .. } => {
        Ok(self.project().map_or(Selection::None, Selection::Project))
      }
      Link::Thread(thread) => self
        .model
        .threads()
        .contains_key(thread)
        .then_some(Selection::Thread(*thread))
        .ok_or_else(|| format!("mikage has no thread `{thread}`")),
    };

    match selection {
      Ok(selection) => {
        self.modal = None;
        self.palette = None;

        self.select(selection);

        if let Link::New { prompt, .. } = link {
          self.place_prompt(prompt);
        }

        true
      }
      Err(error) => {
        self.error = Some(Self::unopened(error));
        false
      }
    }
  }

  pub(crate) fn dequeue(&mut self, run: RunId) {
    self.run(Command::Cancel { run });
  }

  pub(crate) fn detach(&mut self, attachment: &Attachment) {
    self
      .composed_mut()
      .attachments
      .retain(|candidate| candidate != attachment);
  }

  pub(crate) fn detailed(&self, frame: Frame) -> bool {
    let Frame::Wide { width } = frame else {
      return false;
    };

    let shown = self
      .thread()
      .is_some_and(|thread| self.model.threads().contains_key(&thread))
      && self.preferences.details == Visibility::Shown
      && !self.maximized();

    let sidebar = match self.preferences.sidebar {
      Visibility::Hidden => 0.0,
      Visibility::Shown => self.fit_sidebar(width) + 1.0,
    };

    let aside = if self.side_chat().is_some() || self.inspecting() {
      self.fit_inspector(width) + 1.0
    } else {
      0.0
    };

    shown && width - sidebar - aside >= details::ROOM
  }

  pub(crate) fn details_shown(&self) -> bool {
    self.detailed(self.frame)
  }

  pub(crate) fn diff_scope(&self, thread: ThreadId) -> Scope {
    match self.preferences.scope(thread) {
      Scope::Tool { index, run } if self.tool(run, index).is_none() => {
        Scope::Changes
      }
      Scope::Turn { run } if !self.turns(thread).contains(&run) => {
        Scope::Latest
      }
      scope => scope,
    }
  }

  pub(crate) fn diffing(&self) -> bool {
    self.thread().is_some()
      && self.inspecting()
      && self.surface() == Some(Surface::Diff)
  }

  fn disconnected(&mut self, reason: Reason) {
    self.connection = Connection::Offline {
      notice: Visibility::Shown,
      reason,
    };
    self.machine = None;
    self.viewing.clear();
  }

  pub(crate) fn dismiss(&mut self) {
    match &mut self.connection {
      Connection::Offline {
        notice: notice @ Visibility::Shown,
        ..
      } => *notice = Visibility::Hidden,
      Connection::Booting(_)
      | Connection::Live(_)
      | Connection::Offline { .. }
      | Connection::Pending
      | Connection::Unreachable => {
        if self.error.take().is_none() {
          self.pasted = None;
        }
      }
    }
  }

  pub(crate) fn draft_in(&self, thread: ThreadId) -> &Draft {
    self
      .drafts
      .get(&self.draft_of(thread))
      .unwrap_or_else(|| Draft::empty())
  }

  pub(crate) fn draft_in_mut(&mut self, thread: ThreadId) -> &mut Draft {
    self.drafts.entry(self.draft_of(thread)).or_default()
  }

  fn draft_key(&self) -> DraftKey {
    match self.selection {
      Selection::Automations => DraftKey::Automation,
      Selection::Inbox => self
        .question()
        .map_or(DraftKey::Hero, |(question, _)| DraftKey::Answer(question)),
      Selection::None | Selection::Project(_) => DraftKey::Hero,
      Selection::Thread(thread) => self.draft_of(thread),
    }
  }

  fn draft_of(&self, thread: ThreadId) -> DraftKey {
    self
      .edited(thread)
      .map_or(DraftKey::Thread(thread), DraftKey::Queued)
  }

  pub(crate) fn drafted(&self, key: DraftKey) -> bool {
    key != self.draft_key()
      && self.drafts.get(&key).is_some_and(Draft::has_message)
  }

  pub(crate) fn drag_terminal(&mut self, id: u32, drag: &Drag, tx: &mut Tx) {
    let Some(drawer) = self.drawer_mut() else {
      return;
    };

    let cell = drawer.cell;

    let Some(terminal) = drawer.terminal_mut(id) else {
      return;
    };

    match drag.phase {
      Phase::Down => {
        let point = terminal.point(drag.x, drag.y, cell);
        terminal.press(point, drag.clicks);
      }
      Phase::Move => {
        if drag.y < 0.0 {
          terminal.scroll(Terminal::CELL_HEIGHT);
        } else if drag.y > drag.h {
          terminal.scroll(-Terminal::CELL_HEIGHT);
        }

        let point = terminal.point(drag.x, drag.y, cell);

        terminal.extend(point);
      }
      Phase::Up => {
        if terminal.release()
          && let Some(link) = terminal.link.clone()
        {
          self.follow_link(&link.hyperlink.target, tx);
        }
      }
    }
  }

  pub(crate) fn drawer(&self) -> Option<&Drawer> {
    self
      .thread()
      .and_then(|thread| self.drawers.get(&thread))
      .filter(|drawer| drawer.visibility == Visibility::Shown)
  }

  pub(crate) fn drawer_mut(&mut self) -> Option<&mut Drawer> {
    let thread = self.thread()?;
    self.drawers.get_mut(&thread)
  }

  pub(crate) fn drop_folders(&mut self, paths: &[PathBuf]) {
    let (folders, files) = paths
      .iter()
      .partition::<Vec<&PathBuf>, _>(|path| path.is_dir());

    for folder in folders {
      if let Ok(root) = Utf8PathBuf::try_from(folder.clone()) {
        self.run(Command::OpenProject { root });
      }
    }

    if !files.is_empty() {
      self.error = Some(
        "Only folders can be added as projects. Drop files on the composer \
         to attach them."
          .into(),
      );
    }
  }

  fn due(&self, now: i64) -> bool {
    self.mode == Mode::Live
      && self.releases.is_some()
      && self.preferences.update_check == UpdateCheck::Daily
      && self.updates != Updates::Checking
      && self
        .preferences
        .update_checked
        .is_none_or(|checked| !(0..Self::DAY).contains(&(now - checked)))
  }

  pub(crate) fn edit(&mut self, run: RunId) {
    let Some(thread) = self.model.runs().get(&run).map(|run| run.thread) else {
      return;
    };

    if self.model.active(thread) {
      self.error = Some(REWIND_BUSY.into());
      return;
    }

    self.dialog = Some(Dialog::Rewind(run));
  }

  pub(crate) fn edit_comment(&mut self, id: ReviewCommentId, tx: &mut Tx) {
    let Some(thread) = self.thread() else {
      return;
    };

    let review = self.review_mut(thread);

    if !review.busy() {
      review.writing = review.comment(id).map(CommentBox::from);
    }

    self.resume_comment(tx);
  }

  pub(crate) fn edit_instance(
    &mut self,
    harness: &HarnessName,
  ) -> &mut Instance {
    self.instance.entry(harness.clone(), || {
      self
        .harnesses
        .iter()
        .find(|info| info.name == *harness)
        .map_or_else(Instance::default, |info| {
          Instance::new(
            info,
            self.model.settings().text_model(None, harness).as_deref(),
          )
        })
    })
  }

  pub(crate) fn edit_last_queued(&mut self) -> bool {
    if self.editing().is_some() {
      return true;
    }

    let last = self
      .thread()
      .and_then(|thread| self.queued(thread).last().map(|(run, _)| *run));

    let Some(run) = last else {
      return false;
    };

    self.edit_queued(run);

    true
  }

  pub(crate) fn edit_mcp_server(&mut self, server: &McpName) {
    let servers = self.model.settings().mcp_servers();

    if let Some(info) = servers.iter().find(|info| info.name == *server) {
      self.dialog = Some(Dialog::McpServer(McpForm::edit(info)));
    }
  }

  pub(crate) fn edit_queued(&mut self, run: RunId) {
    if self.editing() == Some(run) {
      return;
    }

    let Some(data) = self.model.runs().get(&run) else {
      return;
    };

    let draft = Draft::from(Prompt {
      attachments: data.attachments.clone(),
      fresh: false,
      text: data.prompt.clone(),
    });

    self.cancel_edit();

    self.recalled = None;

    self.drafts.insert(DraftKey::Queued(run), draft);
  }

  pub(crate) fn edited(&self, thread: ThreadId) -> Option<RunId> {
    self.drafts.keys().find_map(|key| match key {
      DraftKey::Queued(run) => self
        .model
        .runs()
        .get(run)
        .is_some_and(|run| run.thread == thread)
        .then_some(*run),
      DraftKey::Answer(_)
      | DraftKey::Automation
      | DraftKey::Hero
      | DraftKey::Thread(_) => None,
    })
  }

  pub(crate) fn editing(&self) -> Option<RunId> {
    self.thread().and_then(|thread| self.edited(thread))
  }

  pub(crate) fn editor(&self) -> Option<Editor> {
    self
      .editors
      .iter()
      .find(|editor| self.preferences.editor.as_deref() == Some(editor.name()))
      .or(self.editors.first())
      .copied()
  }

  pub(crate) fn empty_text(&mut self) {
    let draft = self.composed_mut();

    let focused = draft.text.focused;

    draft.text = TextEdit::default();
    draft.text.focused = focused;

    self.slash = Highlight::default();
  }

  pub(crate) fn end(&mut self, session: SessionId) {
    if self.run(Command::EndSession { session }) {
      self.ending.insert(session);
    }
  }

  pub(crate) fn end_rename(&mut self, commit: bool, tx: &mut Tx) {
    let back = self.renaming.as_mut().and_then(|rename| rename.back.take());

    if commit {
      self.commit_rename();
    } else {
      self.renaming = None;
    }

    if let Some((key, ring)) = back {
      tx.focus(key, ring);
    }
  }

  fn end_terminal(&mut self, id: u32) -> Option<u32> {
    let drawer = self.drawer_mut()?;

    drawer.close(id);

    (drawer.visibility == Visibility::Shown).then_some(drawer.active)
  }

  pub(crate) fn entries(&self) -> Vec<Entry> {
    let Some(palette) = &self.palette else {
      return Vec::new();
    };

    let query = palette.query.text.trim();

    let matches = |text: &str| palette.matches(text);

    match palette.page {
      Some(Page::Appearance) => {
        return Appearance::ALL
          .into_iter()
          .filter(|appearance| matches(appearance.name()))
          .map(Entry::Appearance)
          .collect();
      }
      Some(Page::CopyOther) => {
        return Action::COPY_OTHER
          .into_iter()
          .filter(|action| {
            action.available(self.thread(), self) && matches(&action.name(self))
          })
          .map(Entry::Action)
          .collect();
      }
      Some(Page::Files) => {
        let files = self
          .scope()
          .and_then(|scope| self.files.get(&scope))
          .and_then(Listing::ready)
          .map_or_default(Vec::as_slice);

        return matching(files, query)
          .into_iter()
          .map(|file| Entry::File(file.into()))
          .collect();
      }
      Some(Page::Projects) => {
        let current = self.project();

        let project = |project: &ProjectId| {
          let project = &self.model.projects()[project];
          !project.scratch
            && (matches(&project.name) || matches(project.root.as_str()))
        };

        let (current, others) = self
          .projects()
          .into_iter()
          .filter(project)
          .partition::<Vec<ProjectId>, _>(|project| Some(*project) == current);

        return current
          .into_iter()
          .map(Entry::Project)
          .chain(
            matches(mikage_protocol::Project::SCRATCH)
              .then_some(Entry::Scratch),
          )
          .chain(others.into_iter().map(Entry::Project))
          .collect();
      }
      Some(Page::Scope) => {
        return matches("All projects")
          .then_some(Entry::Scope(None))
          .into_iter()
          .chain(
            self
              .projects_by_name()
              .into_iter()
              .filter(|project| matches(&self.model.projects()[project].name))
              .map(|project| Entry::Scope(Some(project))),
          )
          .collect();
      }
      Some(Page::Snooze) => {
        return SnoozeChoice::local(unix_ms())
          .into_iter()
          .filter(|choice| matches(&choice.label))
          .map(|choice| Entry::Snooze(choice.until))
          .chain(matches("Custom…").then_some(Entry::CustomSnooze))
          .collect();
      }
      Some(Page::Sources) => {
        return ProjectSource::ALL
          .into_iter()
          .filter(|source| matches(source.name()))
          .map(Entry::Source)
          .collect();
      }
      Some(Page::Theme) => {
        let tones = if self.theme(Tone::Dark).id == self.theme(Tone::Light).id {
          vec![None]
        } else {
          Tone::ALL.map(Some).to_vec()
        };

        return tones
          .into_iter()
          .flat_map(|tone| {
            self
              .gallery
              .skins
              .iter()
              .filter(move |skin| {
                tone.is_none_or(|tone| skin.look(tone).is_some())
                  && matches(&skin.name)
              })
              .map(move |skin| Entry::Theme(skin.id.clone(), tone))
          })
          .collect();
      }
      None => {}
    }

    let projects = self.projects();

    let threads = projects.iter().flat_map(|project| {
      self.threads(*project).into_iter().filter(|(thread, _)| {
        self.titled(palette, &self.model.threads()[thread])
      })
    });

    let mut threads = threads.collect::<Vec<(ThreadId, Status)>>();

    threads.sort_by_key(|(_, status)| *status != Status::NeedsYou);

    let entries = Action::ALL
      .into_iter()
      .filter(|action| {
        action.available(self.thread(), self) && matches(&action.name(self))
      })
      .map(Entry::Action)
      .chain(
        Pane::ALL
          .into_iter()
          .filter(|pane| {
            !query.is_empty()
              && [pane.setting(), pane.name(), "Settings"]
                .into_iter()
                .any(&matches)
          })
          .map(Entry::Setting),
      )
      .chain(
        projects
          .iter()
          .filter(|project| matches(&self.model.projects()[project].name))
          .map(|project| Entry::Project(*project)),
      )
      .chain(
        threads
          .into_iter()
          .map(|(thread, status)| Entry::Thread(thread, status)),
      )
      .collect::<Vec<Entry>>();

    let entries =
      if entries.is_empty() && !query.is_empty() && self.project().is_some() {
        vec![Entry::Create]
      } else {
        entries
      };

    let mentions = palette.mentions.iter().filter(|mention| {
      self
        .model
        .threads()
        .get(&mention.thread)
        .is_some_and(|thread| !thread.archived)
    });

    entries
      .into_iter()
      .chain(mentions.cloned().map(Entry::Message))
      .collect()
  }

  pub(crate) fn excerpt(&mut self, id: u32) -> bool {
    let Some(text) = self
      .terminal_mut(id)
      .and_then(|terminal| terminal.selected())
      .filter(|text| !text.trim().is_empty())
    else {
      return false;
    };

    let fence = "`".repeat(
      text
        .split(|c| c != '`')
        .map(str::len)
        .max()
        .unwrap_or_default()
        .max(2)
        + 1,
    );

    let draft = &mut self.composed_mut().text;

    *draft = TextEdit::new(format!(
      "{fence}\n{}\n{fence}\n\n{}",
      text.trim_end(),
      draft.text.trim(),
    ));

    true
  }

  pub(crate) fn failed(&self) -> Option<RunId> {
    self
      .thread()
      .and_then(|thread| self.model.last_run(thread))
      .filter(|(_, run)| {
        run.origin != Origin::Harness
          && matches!(run.state, RunState::Failed { .. })
      })
      .map(|(id, _)| id)
  }

  pub(crate) fn favorite(&self, harness: &HarnessName, model: &str) -> bool {
    self
      .model
      .settings()
      .list(&SettingKey::Favorites {
        harness: harness.clone(),
      })
      .iter()
      .any(|favorite| favorite == model)
  }

  pub(crate) fn field(&self) -> &'static str {
    if self.selection == Selection::Automations {
      "automation-request"
    } else {
      "composer"
    }
  }

  pub(crate) fn field_of(&self, thread: ThreadId) -> &'static str {
    if self.side_chat() == Some(thread) {
      side_chat::FIELD
    } else {
      self.field()
    }
  }

  pub(crate) fn find(&self) -> Option<&Find> {
    self.find.as_ref().filter(|find| match find.searched {
      Searched::Diff => self.diffing(),
      Searched::Terminal(id) => self
        .drawer()
        .is_some_and(|drawer| drawer.terminal(id).is_some()),
      Searched::Thread => true,
    })
  }

  pub(crate) fn find_mut(&mut self) -> Option<&mut Find> {
    self.settle_find();

    self.find.as_mut()
  }

  pub(crate) fn find_text(&mut self, searched: Searched, query: &str) {
    self.find = Some(Find {
      current: None,
      query: TextEdit::new(query),
      searched,
    });
  }

  pub(crate) fn fit_inspector(&self, window: f32) -> f32 {
    let sidebar = if self.preferences.sidebar == Visibility::Shown {
      self.fit_sidebar(window) + 1.0
    } else {
      0.0
    };

    let max = (window * inspector::MAX_SHARE)
      .floor()
      .min(window - sidebar - inspector::ROOM)
      .max(inspector::MIN_WIDTH);

    self
      .preferences
      .inspector_width
      .clamp(inspector::MIN_WIDTH, max)
  }

  pub(crate) fn fit_sidebar(&self, window: f32) -> f32 {
    self.preferences.sidebar_width.clamp(
      sidebar::MIN_WIDTH,
      (window - sidebar::ROOM).max(sidebar::MIN_WIDTH),
    )
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn flush_drafts(&mut self) {
    let current = Drafts::of(self);

    if self
      .drafts_saved
      .as_ref()
      .is_some_and(|(_, saved)| *saved != current)
    {
      self.write_drafts(current);
    }
  }

  pub(crate) fn focus(&mut self, focused: bool) {
    self.window = if focused {
      WindowFocus::Focused
    } else {
      self.hold = Hold::Released;
      WindowFocus::Blurred
    };

    if focused
      && self.connection.remote().is_some()
      && let Some(project) = self.hero()
    {
      self.run(Command::Branches {
        project,
        thread: None,
      });
    }

    if focused {
      self.revisit();
    }

    self.view();
  }

  pub(crate) fn focus_terminal(&mut self, id: u32, focused: bool) {
    if focused {
      self.terminal = Some(id);

      if let Some(drawer) = self.drawer_mut() {
        drawer.activate(id);
      }
    } else if self.terminal == Some(id) {
      self.terminal = None;
    }
  }

  pub(crate) fn fold(&mut self, project: ProjectId) {
    if !self.preferences.collapsed_projects.remove(&project) {
      self.preferences.collapsed_projects.insert(project);
    }
  }

  pub(crate) fn follow_link(&self, target: &str, tx: &mut Tx) {
    if Hyperlink::url(target) {
      tx.open_url(target).ok();
      return;
    }

    if let Some(target) =
      self.locate(target).filter(|target| target.path.exists())
    {
      self.open(&target, tx);
    }
  }

  pub(crate) fn follow_up(&self, alternate: bool) -> FollowUp {
    if self.fresh() {
      return FollowUp::Queue;
    }

    if alternate {
      self.preferences.follow_up.opposite()
    } else {
      self.preferences.follow_up
    }
  }

  pub(crate) fn force_stop(&mut self, run: RunId) {
    if let Some(session) =
      self.model.runs().get(&run).and_then(|run| run.session)
    {
      self.run(Command::EndSession { session });
    }
  }

  pub(crate) fn fork(&mut self, thread: ThreadId, run: Option<RunId>) -> bool {
    self.run(Command::ForkThread { run, thread })
  }

  pub(crate) fn fresh(&self) -> bool {
    self.composed().fresh && self.clearable()
  }

  pub(crate) fn fresh_in(&self, thread: ThreadId) -> bool {
    self.draft_in(thread).fresh && !self.model.conversation(thread).is_empty()
  }

  pub(crate) fn freshen(&mut self) {
    self.composed_mut().fresh = true;

    self.empty_text();
  }

  pub(crate) fn front(&self) -> Layer {
    if self.dialog.is_some() {
      return Layer::Dialog;
    }

    if self.palette.is_some() {
      return Layer::Palette;
    }

    if self.modal.is_some() {
      return Layer::Modal;
    }

    if self.frame.sheet() == Visibility::Shown {
      return Layer::Sheet;
    }

    match self.popover() {
      Some(Popover::Git | Popover::Permissions | Popover::Placement) => {
        return Layer::Popover;
      }
      Some(Popover::Branches(_) | Popover::Picker(_)) => return Layer::Picker,
      None => {}
    }

    let covering = if self.side_chat().is_some() {
      self.frame.narrow()
    } else {
      self.inspecting() && (self.diff.maximized || self.frame.narrow())
    };

    if self.thread().is_some() && covering {
      return Layer::Inspector;
    }

    Layer::Page
  }

  fn give_back(&mut self, key: DraftKey, draft: Draft) {
    let later = self.drafts.remove(&key).unwrap_or_default();

    self.drafts.insert(key, draft.before(later));
  }

  pub(crate) fn hero(&self) -> Option<ProjectId> {
    match self.selection {
      Selection::None => self.projects().first().copied(),
      Selection::Project(project) => Some(project),
      Selection::Automations | Selection::Inbox | Selection::Thread(_) => None,
    }
  }

  pub(crate) fn hidden(&self, harness: &HarnessName, model: &str) -> bool {
    self
      .model
      .settings()
      .list(&SettingKey::Hidden {
        harness: harness.clone(),
      })
      .iter()
      .any(|hidden| hidden == model)
  }

  pub(crate) fn highlights(
    &self,
    site: &str,
    source: &str,
  ) -> Vec<(Vec<Range<usize>>, markdown::Highlight)> {
    self
      .find()
      .map_or_default(|find| find.highlights(site, source))
  }

  pub(crate) fn hint(&mut self, event: TooltipEvent, tx: &mut Tx) -> bool {
    let open = self.context_hint.is_open();

    for effect in self.context_hint.step(event) {
      if let TooltipEffect::WakeAt(due) = effect {
        tx.wake_at_key(Self::HINT, due);
      }
    }

    self.context_hint.is_open() != open
  }

  pub(crate) fn hinting(&self) -> bool {
    self.hold == Hold::Hinting
      && self.terminal.is_none()
      && self.reaches(Area::Navigation)
  }

  pub(crate) fn hits(&self) -> Vec<Hit> {
    let Some(find) = self.find() else {
      return Vec::new();
    };

    match (find.searched, self.thread()) {
      (Searched::Diff, _) => find.hits(&self.diff.sites()),
      (Searched::Terminal(id), _) => self
        .drawer()
        .and_then(|drawer| drawer.terminal(id))
        .map_or_default(|terminal| find.hits(terminal.sites())),
      (Searched::Thread, Some(thread)) => {
        find.hits(&transcript::sites(self, thread))
      }
      (Searched::Thread, None) => Vec::new(),
    }
  }

  pub(crate) fn hold(&mut self, mods: Mods, tx: &mut Tx) {
    self.hold = match (Chord::bare(mods), self.hold) {
      (false, _) => Hold::Released,
      (true, Hold::Released) => {
        let due = tx.clock() + Hold::DELAY;

        tx.wake_at_key(Self::HOLD, due);

        Hold::Pressed(due)
      }
      (true, hold @ (Hold::Hinting | Hold::Pressed(_))) => hold,
    };
  }

  fn hosts(&self, host: Host) -> bool {
    match host {
      Host::Composer => match self.selection {
        Selection::Automations | Selection::Project(_) => true,
        Selection::Inbox => false,
        Selection::None => self.hero().is_some(),
        Selection::Thread(_) => !self.maximized(),
      },
      Host::Details => self.details_shown(),
      Host::Hero => self.hero().is_some(),
    }
  }

  pub(crate) fn hover_terminal(&mut self, id: u32, at: Option<[f32; 2]>) {
    let link = at.and_then(|[x, y]| {
      let drawer = self.drawer()?;

      let terminal = drawer.terminal(id)?;

      let point = terminal.point(x, y, drawer.cell);

      let link = terminal.link_at(point)?;

      (Hyperlink::url(&link.target)
        || self
          .locate(&link.target)
          .is_some_and(|target| target.path.exists()))
      .then_some(TerminalLink {
        hyperlink: link,
        line: point.line,
      })
    });

    if let Some(terminal) = self.terminal_mut(id) {
      terminal.link = link;
    }
  }

  pub(crate) fn idle(&self, thread: ThreadId) -> bool {
    self.model.threads().contains_key(&thread) && !self.model.active(thread)
  }

  pub(crate) fn ignored(&self, run: RunId, now: i64) -> bool {
    self
      .stopping
      .get(&run)
      .is_some_and(|at| now - at >= STOP_TIMEOUT)
  }

  pub(crate) fn inspect(&mut self) {
    self.preferences.inspector = if self.close_side_chat() {
      Visibility::Shown
    } else {
      self.preferences.inspector.toggle()
    };

    if self.preferences.inspector == Visibility::Shown {
      match self.surface() {
        Some(Surface::Diff) | None => self.show_diff(),
        Some(Surface::File) => self.refresh(),
      }
    }
  }

  pub(crate) fn inspecting(&self) -> bool {
    self.preferences.inspector == Visibility::Shown
      && self.side_chat().is_none()
  }

  pub(crate) fn label(&self, harness: &HarnessName) -> String {
    self
      .harnesses
      .iter()
      .find(|info| info.name == *harness)
      .map_or_else(|| harness.to_string(), |info| info.label.clone())
  }

  fn launch(&mut self, thread: ThreadId, id: u32) -> Option<Terminal> {
    let worktree = self.model.threads().get(&thread)?.worktree.clone();

    #[cfg(not(target_arch = "wasm32"))]
    if self.mode == Mode::Live {
      return match Terminal::spawn(id, &worktree, self.waker.clone()) {
        Ok(terminal) => Some(terminal),
        Err(error) => {
          self.error = Some(error.to_string());
          None
        }
      };
    }

    Some(Terminal::canned(
      id,
      &format!("{} % ", worktree.file_name().unwrap_or(worktree.as_str())),
    ))
  }

  fn leave(&mut self, threads: &[ThreadId]) {
    if let Some(open) = self.thread()
      && threads.contains(&open)
    {
      self.select(self.after(open, threads));
    }
  }

  fn lineage(&self, thread: ThreadId) -> Vec<(ThreadId, Status)> {
    std::iter::once((thread, Status::of_thread(self, thread)))
      .chain(
        self
          .model
          .threads()
          .iter()
          .filter(|(_, child)| {
            child.parent == Some(thread) && self.nested(child)
          })
          .flat_map(|(child, _)| self.lineage(*child)),
      )
      .collect()
  }

  pub(crate) fn list_branches(&mut self, project: ProjectId) {
    self.branches.insert(project, Listing::Loading);

    self.run(Command::Branches {
      project,
      thread: None,
    });
  }

  pub(crate) fn list_changes(&mut self) {
    let Some(dialog) = self.commit_dialog_mut() else {
      return;
    };

    dialog.files = Listing::Loading;

    let thread = dialog.thread;

    let listed = self.run(Command::Diff {
      options: CommitDialog::options(),
      thread,
    });

    if !listed && let Some(dialog) = self.commit_dialog_mut() {
      dialog.files = Listing::Failed;
    }
  }

  fn list_files(&mut self, scope: (ProjectId, Option<ThreadId>)) {
    self.files.insert(scope, Listing::Loading);

    self.run(Command::Files {
      project: scope.0,
      thread: scope.1,
    });
  }

  pub(crate) fn list_harnesses(&mut self) {
    self.harnesses = self.model.settings().harnesses(&self.builtins);
  }

  pub(crate) fn listed(&self) -> Vec<&HarnessName> {
    let active = self.active();

    let mut listed = self
      .harnesses
      .iter()
      .filter(|info| info.enabled || info.name == active)
      .map(|info| &info.name)
      .filter(|name| {
        **name == active
          || self.model.harnesses().get(*name).is_none_or(|probe| {
            !matches!(
              probe.status,
              ProbeStatus::Disabled | ProbeStatus::Missing
            )
          })
      })
      .collect::<Vec<&HarnessName>>();

    listed.sort_by_key(|name| self.unready(name).is_some());

    listed
  }

  pub(crate) fn lit(&self, thread: ThreadId) -> bool {
    if self.batch.is_empty() {
      self.selection == Selection::Thread(thread)
    } else {
      self.batch.contains(thread)
    }
  }

  fn load_changes(
    &mut self,
    thread: ThreadId,
    options: &DiffOptions,
    files: Option<&[FileDiff]>,
  ) {
    if *options == CommitDialog::options()
      && let Some(dialog) = self.commit_dialog_of(thread)
    {
      dialog.load(files);
    }
  }

  pub(crate) fn locate(&self, url: &str) -> Option<Target> {
    let location = Location::parse(url)?;

    let path = Utf8Path::new(location.path);

    let worktree = self
      .thread()
      .and_then(|thread| self.model.threads().get(&thread))
      .map(|thread| &thread.worktree);

    let path = if path.is_absolute() {
      path.to_owned()
    } else {
      worktree?.join(path)
    };

    let root = worktree
      .filter(|worktree| path.starts_with(worktree))
      .cloned();

    Some(Target::new(path).position(location.position).root(root))
  }

  pub(crate) fn locked(&self) -> Option<&HarnessName> {
    self
      .thread()
      .and_then(|thread| self.model.threads().get(&thread))
      .and_then(|thread| thread.harness.as_ref())
  }

  pub(crate) fn look(&self, tone: Tone) -> &'static Look {
    self
      .theme(tone)
      .look(tone)
      .unwrap_or_else(|| gallery::ink(tone))
  }

  pub(crate) fn mark_unread(&mut self, thread: ThreadId) {
    self.run(Command::MarkUnread { thread });
  }

  pub(crate) fn markdown(&self, thread: ThreadId) -> String {
    let title = self
      .model
      .threads()
      .get(&thread)
      .map_or("", |thread| thread.title.as_str());

    let runs = self
      .model
      .runs_of(thread)
      .filter(|(_, run)| !run.rewound)
      .flat_map(|(_, run)| {
        let answer = run
          .transcript
          .items()
          .iter()
          .filter_map(|item| match item {
            Item::Message { text } => Some(text.trim()),
            _ => None,
          })
          .collect::<Vec<&str>>()
          .join("\n\n");

        (run.origin != Origin::Harness)
          .then(|| format!("## You\n\n{}", run.message().trim()))
          .into_iter()
          .chain((!answer.is_empty()).then(|| format!("## Agent\n\n{answer}")))
      });

    [format!("# {title}")]
      .into_iter()
      .chain(runs)
      .collect::<Vec<String>>()
      .join("\n\n")
      + "\n"
  }

  pub(crate) fn marks(
    &self,
    theme: &Theme,
    site: &str,
    text: &str,
    window: &Range<usize>,
  ) -> Vec<TextHighlight> {
    self
      .find()
      .map_or_default(|find| find.marks(theme, site, text, window))
  }

  pub(crate) fn maximized(&self) -> bool {
    self.inspecting() && self.diff.maximized
  }

  pub(crate) fn mcp_form_mut(&mut self) -> &mut McpForm {
    if !matches!(self.dialog, Some(Dialog::McpServer(_))) {
      self.dialog = Some(Dialog::McpServer(McpForm::default()));
    }

    match &mut self.dialog {
      Some(Dialog::McpServer(form)) => form,
      _ => unreachable!("the dialog was just set"),
    }
  }

  pub(crate) fn measure_terminals(&mut self, cell: f32) {
    for drawer in self.drawers.values_mut() {
      drawer.measure(cell);
    }
  }

  pub(crate) fn mention(&self) -> Option<&str> {
    let text = &self.composed().text.text;

    if text.ends_with(char::is_whitespace) {
      return None;
    }

    text.rsplit(char::is_whitespace).next()?.strip_prefix('@')
  }

  pub(crate) fn model_of(&self, id: ThreadId) -> Option<(HarnessName, String)> {
    let thread = self.model.threads().get(&id)?;

    let harness = thread.harness.clone()?;

    let options = self
      .model
      .sessions()
      .values()
      .rev()
      .find(|session| session.thread == id && !session.options.is_empty())
      .map_or_else(
        || self.catalog(&harness),
        |session| session.options.as_slice(),
      );

    let option = Category::Model.find(options)?;

    let model = option.label(option.chosen(&thread.config)).to_owned();

    Some((harness, model))
  }

  pub(crate) fn models(&self, picker: &Picker) -> Models<'_> {
    let query = picker.search.text.trim();

    let tab = self.tab(picker);

    let fold = Fold::default();

    let favorites = picker.favorites();

    let mut models = self
      .listed()
      .into_iter()
      .filter(|harness| match self.locked() {
        Some(locked) => *harness == locked,
        None => favorites || !query.is_empty() || **harness == tab,
      })
      .filter(|harness| self.unready(harness).is_none())
      .filter_map(|harness| {
        let option = Category::Model.find(self.catalog(harness))?;

        Some(
          option
            .values
            .iter()
            .map(move |value| (harness, option, value)),
        )
      })
      .flatten()
      .filter(|(harness, _, value)| {
        !favorites || self.favorite(harness, &value.value)
      })
      .filter(|(harness, _, value)| !self.hidden(harness, &value.value))
      .filter(|(_, _, value)| {
        query.is_empty() || !fold.find(&value.name, query).is_empty()
      })
      .collect::<Vec<(&HarnessName, &ConfigOption, &ConfigValue)>>();

    models
      .sort_by_key(|(harness, _, value)| !self.favorite(harness, &value.value));

    let selected = self.selected();

    let short = models
      .iter()
      .enumerate()
      .filter(|(index, (harness, _, value))| {
        *index < Self::SHOWN
          || self.favorite(harness, &value.value)
          || selected.as_ref().is_some_and(|(active, model)| {
            active == *harness && *model == value.value
          })
      })
      .map(|(_, model)| *model)
      .collect::<Vec<(&HarnessName, &ConfigOption, &ConfigValue)>>();

    let folds = query.is_empty() && !favorites && short.len() < models.len();

    Models {
      folds,
      shown: if folds && !picker.more { short } else { models },
    }
  }

  pub(crate) fn neighbor(&self) -> Option<(ThreadId, &Thread)> {
    let threads = self.model.threads();

    let (own, worktree) = if let Some(id) = self.thread() {
      let thread = threads.get(&id).filter(|_| self.model.in_checkout(id))?;

      (Some((id, thread)), &thread.worktree)
    } else {
      let project = self
        .hero()
        .filter(|hero| self.placement(*hero) == Placement::Checkout)?;

      (None, &self.model.projects().get(&project)?.root)
    };

    threads
      .iter()
      .map(|(id, thread)| (*id, thread))
      .filter(|(id, thread)| {
        thread.worktree == *worktree
          && self.model.active(*id)
          && own.is_none_or(|(own, data)| {
            own != *id && thread.parent != Some(own) && data.parent != Some(*id)
          })
      })
      .min_by_key(|(id, _)| self.model.running(*id).is_none())
  }

  fn nested(&self, thread: &Thread) -> bool {
    thread
      .parent
      .and_then(|parent| self.model.threads().get(&parent))
      .is_some_and(|parent| Shelf::of(parent) == Shelf::of(thread))
  }

  pub(crate) fn new() -> Self {
    let (sender, receiver) = mpsc::channel();

    Self {
      alerts: Vec::new(),
      asked: HashMap::new(),
      #[cfg(not(target_arch = "wasm32"))]
      attachments: None,
      automation_draft: AutomationDraft::default(),
      automation_filter: AutomationFilter::default(),
      badge: 0,
      batch: Batch::default(),
      behind: false,
      branches: HashMap::new(),
      builtins: Vec::new(),
      card: Card::Hidden,
      checked: None,
      chimes: Vec::new(),
      choices: Choices::default(),
      cite: None,
      clock: WallClock::default(),
      cloned: Vec::new(),
      connection: Connection::Pending,
      consent: Consent::Unasked,
      context_hint: TooltipState::tooltip().open_delay(0.5).interactive(false),
      copied: None,
      cursor: None,
      days: Slot::default(),
      dialog: None,
      diff: DiffPanel::default(),
      dismissed: None,
      drafts: BTreeMap::new(),
      #[cfg(not(target_arch = "wasm32"))]
      drafts_saved: None,
      #[cfg(not(target_arch = "wasm32"))]
      drafts_unsaved: None,
      drawers: HashMap::new(),
      drop_ring: Visibility::Hidden,
      editors: Vec::new(),
      error: None,
      ending: HashSet::new(),
      expanded: HashSet::new(),
      file: FilePanel::default(),
      files: HashMap::new(),
      find: None,
      folders: None,
      frame: Frame::Wide {
        width: f32::INFINITY,
      },
      front: Surface::default(),
      gallery: Gallery::default(),
      install: Install::default(),
      instance: Slot::default(),
      keymap: Keymap::default(),
      keymap_problems: Vec::new(),
      keymap_saved: None,
      launched: 0,
      link: None,
      linked: None,
      machine: None,
      #[cfg(not(target_arch = "wasm32"))]
      menu: None,
      minimap: Minimap::default(),
      modal: None,
      mode: Mode::Live,
      harnesses: Vec::new(),
      history: History::default(),
      hold: Hold::default(),
      model: mikage_protocol::State::default(),
      outcome: None,
      palette: None,
      pasted: None,
      placement: Slot::default(),
      popover: None,
      preferences: Preferences::default(),
      #[cfg(not(target_arch = "wasm32"))]
      preferences_saved: None,
      provider: None,
      rebind: None,
      recalled: None,
      receiver,
      releases: None,
      renaming: None,
      resizing: None,
      sampled: None,
      scrolled: Live::new(0.0),
      settled: Visibility::Hidden,
      selection: Selection::None,
      sender,
      settings_project: None,
      sides: HashMap::new(),
      skipped: HashSet::new(),
      slash: Highlight::default(),
      snoozed: Visibility::Hidden,
      sounds: HashMap::new(),
      stopping: HashMap::new(),
      streams: HashMap::new(),
      tails: HashMap::new(),
      terminal: None,
      thumbnails: Thumbnails::default(),
      timings: HashMap::new(),
      title: Self::NAME.into(),
      undo: None,
      uninstalled: Visibility::Hidden,
      updates: Updates::default(),
      version: Version::running(),
      viewing: HashSet::new(),
      waker: None,
      window: WindowFocus::Focused,
    }
  }

  pub(crate) fn notice(&self) -> Option<&str> {
    self
      .outage()
      .map(Reason::text)
      .or(self.error.as_deref())
      .or_else(|| self.pasted.as_ref().map(|(notice, _)| notice.as_str()))
  }

  pub(crate) fn notify_by(&mut self, mode: NotificationMode) {
    if !mode.notifies() {
      self.consent = Consent::Unasked;
      self.preferences.notifications = mode;
      return;
    }

    self.consent = Consent::Asked(mode);

    let outbox = self.outbox();

    rune_notify::request_permission(move |permission| {
      outbox.send(Message::Permission { mode, permission });
    });
  }

  pub(crate) fn numbered(&self, index: usize) -> Option<ThreadId> {
    self.row_threads().get(index).copied()
  }

  pub(crate) fn offline(&self) -> bool {
    matches!(self.connection, Connection::Offline { .. })
  }

  pub(crate) fn on_default(&self, thread: ThreadId) -> bool {
    self.model.threads().get(&thread).is_some_and(|thread| {
      thread.branch.is_some()
        && self
          .branches
          .get(&thread.project)
          .and_then(Listing::ready)
          .is_some_and(|branches| branches.default == thread.branch)
    })
  }

  pub(crate) fn open(&self, target: &Target, tx: &mut Tx) {
    match self.editor() {
      Some(editor) => editor.open(target),
      None => {
        tx.reveal_path(&target.path).ok();
      }
    }
  }

  pub(crate) fn open_automation(&mut self, id: AutomationId) {
    let Some(automation) = self.model.automations().get(&id) else {
      return;
    };

    match self.model.home(automation) {
      Some(thread) => self.select(Selection::Thread(thread)),
      None => {
        self.run(Command::OpenAutomation { automation: id });
      }
    }
  }

  pub(crate) fn open_branches(&mut self, intent: BranchIntent, tx: &mut Tx) {
    let Some(thread) = self.thread() else {
      return;
    };

    let Some(project) = self
      .model
      .threads()
      .get(&thread)
      .map(|thread| thread.project)
    else {
      return;
    };

    let mut picker = BranchPicker::new(intent, thread);

    let listed = self.run(Command::Branches {
      project,
      thread: Some(thread),
    });

    if !listed {
      picker.listing = Listing::Failed;
    }

    self.popover = Some(Popover::Branches(picker));

    tx.focus_when_shown(BranchPicker::FIELD, false);
  }

  pub(crate) fn open_comment(&mut self, id: ReviewCommentId, tx: &mut Tx) {
    let Some(thread) = self.thread() else {
      return;
    };

    let Some(comment) = self.review(thread).comment(id) else {
      return;
    };

    let path = comment.quote.path.clone();

    let Some(scope) = comment.quote.scope() else {
      let line = comment.quote.line();

      self.open_file(path, None);

      self.file.go(line);

      return;
    };

    let scope = match self.source(thread) {
      Source::Remote(shown) if Scope::from(shown) == scope => {
        self.diff_scope(thread)
      }
      Source::Files(_) | Source::NoTurns | Source::Remote(_) => scope,
    };

    self.diff.target = Some(id);

    self.open_diff(scope, Some(path));

    self.reveal_comment(tx);
  }

  pub(crate) fn open_commit(&mut self, tx: &mut Tx) {
    let Some(thread) = self.thread() else {
      return;
    };

    let branch = self
      .model
      .threads()
      .get(&thread)
      .and_then(|thread| thread.branch.clone());

    self.popover = None;

    self.dialog = Some(Dialog::Commit(CommitDialog::new(branch, thread)));

    self.list_changes();

    tx.focus_when_shown(CommitDialog::FIELD, false);
  }

  pub(crate) fn open_diff(&mut self, scope: Scope, path: Option<String>) {
    if let Scope::Tool { run, .. } | Scope::Turn { run } = scope
      && let Some(side) = self.side_chat()
      && self
        .model
        .runs()
        .get(&run)
        .is_some_and(|run| run.thread == side)
    {
      self.select(Selection::Thread(side));
    }

    self.close_side_chat();

    let Some(thread) = self.thread() else {
      return;
    };

    self.preferences.pick(thread, scope);

    self.diff.ask(thread, path);

    self.preferences.inspector = Visibility::Shown;

    self.show_diff();
  }

  pub(crate) fn open_file(&mut self, path: String, line: Option<u32>) {
    self.close_side_chat();

    let Some(thread) = self.thread() else {
      return;
    };

    self.file.open(thread, path);

    self.file.mark(line);

    self.front = Surface::File;

    self.preferences.inspector = Visibility::Shown;

    self.read_file();

    self.settle_review();
  }

  pub(crate) fn open_find(&mut self, searched: Searched, tx: &mut Tx) {
    self.settle_find();

    let find = self.find.get_or_insert_default();

    find.query.anchor = 0;

    find.query.focus = find.query.text.len();

    let moved = find.searched != searched;

    find.searched = searched;

    if moved {
      self.search(tx);
    }

    tx.focus_when_shown("find", false);
  }

  pub(crate) fn open_link(&mut self, url: &str, tx: &mut Tx) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some((handle, _)) = &self.menu {
      handle.focus();
    }

    match url.parse::<Link>() {
      Ok(link) => {
        self.link = Some(link);

        if self.deliver_link() {
          tx.focus_when_shown("composer", false);
        }
      }
      Err(error) => self.error = Some(Self::unopened(error)),
    }
  }

  pub(crate) fn open_palette(&mut self, page: Option<Page>, tx: &mut Tx) {
    self.palette = Some(CommandPalette {
      page,
      ..CommandPalette::default()
    });

    tx.focus_when_shown("palette-input", false);
  }

  fn open_picker(&mut self, picker: Picker, tx: &mut Tx) {
    self.open_popover(Popover::Picker(picker));

    tx.focus_when_shown("model-search", false);
  }

  pub(crate) fn open_popover(&mut self, popover: Popover) {
    self.popover = Some(popover);
  }

  pub(crate) fn open_terminal(&mut self, split: Option<Split>) -> Option<u32> {
    let thread = self.thread()?;

    let drawer = self.drawers.entry(thread).or_default();

    if split.is_some() && !drawer.splittable() {
      return None;
    }

    let id = drawer.next_id();

    let terminal = self.launch(thread, id)?;

    let drawer = self.drawers.get_mut(&thread)?;

    match split {
      Some(split) => drawer.split(terminal, split),
      None => drawer.add(terminal),
    }

    Some(id)
  }

  pub(crate) fn open_viewer(&mut self, items: Vec<Attachment>, index: usize) {
    self.modal = Some(Modal::Viewer(Viewer::new(
      items,
      index,
      self.waker.as_ref(),
    )));
  }

  pub(crate) fn options(&self) -> (&[ConfigOption], BTreeMap<String, String>) {
    let thread = self
      .thread()
      .and_then(|thread| Some((thread, self.model.threads().get(&thread)?)));

    let own = thread.and_then(|(id, _)| {
      self
        .model
        .sessions()
        .values()
        .rev()
        .find(|session| session.thread == id && !session.options.is_empty())
    });

    let options = match own {
      Some(session) => session.options.as_slice(),
      None => self.catalog(&self.active()),
    };

    let config = if let Some((_, thread)) = thread {
      thread.config.clone()
    } else {
      let harness = self.active();

      let mut config = self.model.settings().config(self.project(), &harness);

      config.extend(self.choices().config(&harness));

      config
    };

    (options, config)
  }

  pub(crate) fn outage(&self) -> Option<Reason> {
    match self.connection {
      Connection::Offline {
        notice: Visibility::Shown,
        reason,
      } => Some(reason),
      Connection::Booting(_)
      | Connection::Live(_)
      | Connection::Offline { .. }
      | Connection::Pending
      | Connection::Unreachable => None,
    }
  }

  fn outbox(&self) -> Outbox {
    Outbox {
      sender: self.sender.clone(),
      waker: self.waker.clone(),
    }
  }

  pub(crate) fn paste(&mut self, content: &ClipboardContent) -> bool {
    if let Some(id) = self.terminal
      && let Some(terminal) =
        self.drawer_mut().and_then(|drawer| drawer.terminal_mut(id))
    {
      if content.has_plain() {
        terminal.paste(content.text());
      }

      return false;
    }

    #[cfg(not(target_arch = "wasm32"))]
    if self.composable() && self.paste_file(content) {
      return true;
    }

    self.compose(content.text())
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn paste_file(&mut self, content: &ClipboardContent) -> bool {
    if self.answering().is_some() {
      return false;
    }

    let (name, contents, notice) = match Pasted::new(content) {
      Pasted::Files(paths) => {
        self.attach_paths(paths);
        return true;
      }
      Pasted::Image(image) => (Pasted::IMAGE, image.png(), None),
      Pasted::Inline => return false,
      Pasted::LargeText(text) => (
        PastedText::FILE,
        text.0.as_bytes(),
        Some((text.notice(), unix_ms())),
      ),
    };

    let Some(attachments) = &self.attachments else {
      return false;
    };

    let shrunk = Shrunk::new(name, contents, Attachment::IMAGE);

    let saved = match &shrunk {
      None => attachments.save(name, contents),
      Some(shrunk) => attachments.save(&shrunk.name, &shrunk.contents),
    };

    match saved {
      Ok(attachment) => {
        if self.take(attachment) {
          self.pasted = notice.or(self.pasted.take());
        }
      }
      Err(error) => self.error = Some(error.to_string()),
    }

    true
  }

  pub(crate) fn paused(&self, thread: ThreadId) -> bool {
    self
      .model
      .threads()
      .get(&thread)
      .is_some_and(Thread::paused)
  }

  pub(crate) fn pending(
    &self,
    thread: ThreadId,
  ) -> Option<(ApprovalId, &Approval)> {
    self.model.pending(thread).next()
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn persist(&mut self) {
    let Some((path, saved)) = &mut self.preferences_saved else {
      return;
    };

    if self.resizing.is_some() {
      return;
    }

    if *saved == self.preferences {
      return;
    }

    if let Err(error) = self.preferences.save(path) {
      self.error = Some(error.to_string());
    }

    saved.clone_from(&self.preferences);
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn persist_drafts(&mut self, now: i64) -> bool {
    let Some((_, saved)) = &self.drafts_saved else {
      return false;
    };

    let current = Drafts::of(self);

    if *saved == current {
      self.drafts_unsaved = None;
      return false;
    }

    let since = match self.drafts_unsaved.take() {
      Some((unsaved, since)) if unsaved == current => since,
      _ => now,
    };

    if now - since < Self::DEBOUNCE {
      self.drafts_unsaved = Some((current, since));
      return true;
    }

    self.write_drafts(current);

    false
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn persist_keymap(&mut self) {
    let Some((path, saved)) = &mut self.keymap_saved else {
      return;
    };

    if *saved == self.keymap {
      return;
    }

    match self.keymap.save(path) {
      Ok(()) => self.keymap_problems.clear(),
      Err(error) => self.error = Some(error.to_string()),
    }

    saved.clone_from(&self.keymap);
  }

  pub(crate) fn pick(&mut self, index: usize) -> bool {
    let Some((id, option)) = self.question().and_then(|(id, approval)| {
      Some((id, approval.options.get(index)?.id.clone()))
    }) else {
      return false;
    };

    self.resolve(id, ApprovalResponse::Selected { option });

    true
  }

  pub(crate) fn pick_beside(
    &mut self,
    thread: ThreadId,
    forward: bool,
  ) -> ThreadId {
    let visible = self.visible();

    let beside = visible
      .iter()
      .position(|row| *row == thread)
      .and_then(|index| {
        if forward {
          visible.get(index + 1)
        } else {
          visible.get(index.checked_sub(1)?)
        }
      })
      .copied()
      .unwrap_or(thread);

    self.card = Card::Hidden;

    self.batch.extend(beside, &visible, Some(thread));

    beside
  }

  pub(crate) fn pick_one(&mut self, thread: ThreadId) {
    let open = self.thread().filter(|open| self.visible().contains(open));

    self.card = Card::Hidden;

    self.batch.toggle(thread, open);
  }

  pub(crate) fn pick_through(&mut self, thread: ThreadId) {
    let visible = self.visible();

    self.card = Card::Hidden;

    self.batch.extend(thread, &visible, self.thread());
  }

  pub(crate) fn picked(&self) -> Vec<ThreadId> {
    if self.batch.is_empty() {
      return Vec::new();
    }

    self
      .visible()
      .into_iter()
      .filter(|thread| self.batch.contains(*thread))
      .collect()
  }

  pub(crate) fn picker(&self) -> Option<&Picker> {
    match self.popover() {
      Some(Popover::Picker(picker)) => Some(picker),
      Some(
        Popover::Branches(_)
        | Popover::Git
        | Popover::Permissions
        | Popover::Placement,
      )
      | None => None,
    }
  }

  pub(crate) fn picker_mut(&mut self) -> Option<&mut Picker> {
    match self.popover_mut() {
      Some(Popover::Picker(picker)) => Some(picker),
      Some(
        Popover::Branches(_)
        | Popover::Git
        | Popover::Permissions
        | Popover::Placement,
      )
      | None => None,
    }
  }

  fn place_prompt(&mut self, prompt: LinkedPrompt) {
    let draft = self.composed_mut();

    self.linked =
      Some(if draft.has_message() && draft.text.text != prompt.text() {
        Linked::Waiting(prompt)
      } else {
        draft.text = TextEdit::new(prompt.text());

        Linked::Placed(prompt.hidden())
      });
  }

  pub(crate) fn placement(&self, project: ProjectId) -> Placement {
    self
      .placement
      .get(&project)
      .cloned()
      .unwrap_or(Placement::Worktree { base: None })
  }

  pub(crate) fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
    let now = unix_ms();

    let mut changed = self.hint(TooltipEvent::Tick { now: clock }, tx);

    self.settle_find();

    self.settle_popover();

    let hold = self.hold.tick(clock);

    changed |= hold != self.hold;

    self.hold = hold;

    while let Ok(message) = self.receiver.try_recv() {
      let unasked = matches!(
        &message,
        Message::Reply {
          command: Command::StartSideChat { attachments, text, .. },
          result: Ok(_),
        } if attachments.is_empty() && text.to_string().is_empty(),
      );

      if let Message::Notification(Notification::Event(Record {
        event: Event::StepsSummarized { .. } | Event::ThreadTitled { .. },
        ..
      })) = message
      {
        tx.animated();
      }

      let hero = matches!(
        message,
        Message::Reply {
          result: Ok(Response::ProjectOpened { .. }),
          ..
        } | Message::Select(Selection::Project(_)),
      );

      self.receive(message, now);

      if hero {
        tx.focus_when_shown("composer", false);
      }

      if unasked {
        tx.focus_when_shown(side_chat::FIELD, false);
      }

      changed = true;
    }

    for drawer in self.drawers.values_mut() {
      changed |= drawer.pump();
    }

    changed |= self.thumbnails.landed();

    self.settle_dialog();

    if self.modal != Some(Modal::Settings(Pane::Keybindings)) {
      self.rebind = None;
    }

    if self.due(now) {
      self.check(now);
    }

    #[cfg(not(target_arch = "wasm32"))]
    self.persist();

    #[cfg(not(target_arch = "wasm32"))]
    self.persist_keymap();

    #[cfg(not(target_arch = "wasm32"))]
    self.sync_menu();

    #[cfg(not(target_arch = "wasm32"))]
    if self.persist_drafts(now) {
      tx.wake_after(Duration::from_millis(Self::DEBOUNCE.unsigned_abs()));
    }

    let shown = self
      .thread()
      .filter(|thread| {
        self.preferences.inspector == Visibility::Shown
          || self.model.in_checkout(*thread)
      })
      .and_then(|thread| self.model.threads().get(&thread))
      .map(|thread| thread.project);

    if self.connection.remote().is_some()
      && let Some(project) = self.hero().or(shown)
      && !self.branches.contains_key(&project)
    {
      self.list_branches(project);
    }

    let listing = self.mention().is_some()
      || self
        .palette
        .as_ref()
        .is_some_and(|palette| palette.page == Some(Page::Files));

    if !listing {
      self.files.clear();
    }

    self.reveal_comment(tx);

    if self.connection.remote().is_some()
      && listing
      && let Some(scope) = self.scope()
      && !self.files.contains_key(&scope)
    {
      self.list_files(scope);
    }

    if let Some(wait) = self.sample(now) {
      tx.wake_after_key(Self::SAMPLE, wait);
    }

    for alert in self.alerts.drain(..) {
      alert.post();
    }

    for sound in self.chimes.drain(..) {
      if cfg!(not(target_arch = "wasm32")) {
        self
          .sounds
          .entry(sound)
          .or_insert_with(|| sound.player())
          .play();
      }
    }

    if let Some((_, at)) = &self.undo {
      let left = at + Undo::DURATION - now;

      if left > 0 {
        tx.wake_after(Duration::from_millis(left.unsigned_abs()));
      } else {
        self.undo = None;
        changed = true;
      }
    }

    if let Some((_, at)) = self.pasted {
      let left = at + Self::PASTED - now;

      if left > 0 {
        tx.wake_after(Duration::from_millis(left.unsigned_abs()));
      } else {
        self.pasted = None;
        changed = true;
      }
    }

    let badge = self.attention();

    if badge != self.badge {
      self.badge = badge;
      rune::taskbar::set_badge((badge > 0).then_some(AppBadge::Count(badge)))
        .ok();
    }

    let title = self.title();

    if title != self.title {
      tx.set_title(title.clone());
      self.title = title;
    }

    if let Some(Modal::Viewer(Viewer {
      player: Some(player),
      ..
    })) = &self.modal
      && (player.is_playing() || player.is_seeking())
    {
      tx.wake_after(Self::PLAYBACK);
      changed = true;
    }

    changed
  }

  pub(crate) fn popover(&self) -> Option<&Popover> {
    self
      .popover
      .as_ref()
      .filter(|popover| self.hosts(popover.host()))
  }

  fn popover_mut(&mut self) -> Option<&mut Popover> {
    let hosted = self.popover().is_some();

    self.popover.as_mut().filter(|_| hosted)
  }

  fn prefill(&mut self, text: &str) {
    if text.trim().is_empty() {
      return;
    }

    let draft = &mut self.composed_mut().text;

    let typed = draft.text.trim();

    *draft = TextEdit::new(if typed.is_empty() {
      text.to_owned()
    } else {
      format!("{text}\n\n{typed}")
    });
  }

  pub(crate) fn probe(&mut self, harness: Option<HarnessName>) {
    self.run(Command::Probe { harness });
  }

  pub(crate) fn project(&self) -> Option<ProjectId> {
    match self.selection {
      Selection::Automations => match self.automation_draft.destination {
        Destination::Latest => self.projects().first().copied(),
        Destination::Project(project) => Some(project),
        Destination::Scratch => self.model.scratch(),
      },
      Selection::Inbox => self.projects().first().copied(),
      Selection::None | Selection::Project(_) => self.hero(),
      Selection::Thread(thread) => self
        .model
        .threads()
        .get(&thread)
        .map(|thread| thread.project),
    }
  }

  pub(crate) fn project_name(&self, project: ProjectId) -> &str {
    self
      .model
      .projects()
      .get(&project)
      .map_or("", |project| project.name.as_str())
  }

  pub(crate) fn projects(&self) -> Vec<ProjectId> {
    let latest = |project: ProjectId| {
      self.model.threads_of(project).next_back().map(|(id, _)| id)
    };

    let mut projects =
      self.model.projects().keys().copied().collect::<Vec<_>>();

    projects.sort_by_key(|project| Reverse((latest(*project), *project)));

    projects
  }

  pub(crate) fn projects_by_name(&self) -> Vec<ProjectId> {
    let mut projects = self
      .model
      .projects()
      .keys()
      .copied()
      .collect::<Vec<ProjectId>>();

    projects.sort_by_key(|project| {
      self.model.projects()[project].name.to_lowercase()
    });

    projects
  }

  pub(crate) fn projects_folder(&self) -> String {
    self
      .project()
      .into_iter()
      .chain(self.projects())
      .filter_map(|project| self.model.projects().get(&project))
      .find(|project| !project.scratch)
      .and_then(|project| project.root.parent())
      .map_or_else(|| "~".into(), ToString::to_string)
  }

  pub(crate) fn pull(&mut self) {
    if let Some(thread) = self.thread() {
      self.run(Command::Pull { thread });
    }
  }

  pub(crate) fn push(&mut self) {
    let Some(thread) = self.thread() else {
      return;
    };

    let branch = self
      .model
      .threads()
      .get(&thread)
      .and_then(|thread| thread.branch.clone());

    if self.asks_to_commit(thread)
      && let Some(branch) = branch
    {
      self.dialog = Some(Dialog::Confirm(Confirm::Push { branch, thread }));

      return;
    }

    let branch = branch.filter(|_| self.model.in_checkout(thread));

    self.run(Command::Push { branch, thread });
  }

  pub(crate) fn question(&self) -> Option<(ApprovalId, &Approval)> {
    self
      .pending(self.attended()?)
      .filter(|(_, approval)| Self::asks(approval))
  }

  pub(crate) fn queued(&self, thread: ThreadId) -> Vec<(RunId, &Run)> {
    self
      .model
      .queue(thread)
      .into_iter()
      .filter(|(_, run)| !self.steering(run))
      .collect()
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn quit(&mut self, _: &mut Tx) {
    self.persist();
    self.flush_drafts();
  }

  pub(crate) fn quote(&mut self, text: &str) {
    let quote = text
      .trim()
      .lines()
      .map(|line| format!("> {line}").trim_end().to_owned())
      .collect::<Vec<String>>()
      .join("\n");

    let draft = &mut self.composed_mut().text;

    *draft = TextEdit::new(format!("{quote}\n\n{}", draft.text.trim()));
  }

  pub(crate) fn reaches(&self, area: Area) -> bool {
    match self.front() {
      Layer::Dialog | Layer::Palette => false,
      Layer::Modal => match self.modal {
        Some(Modal::Settings(_) | Modal::Usage(_)) | None => {
          area == Area::General
        }
        Some(Modal::Viewer(_)) => false,
      },
      Layer::Inspector
      | Layer::Page
      | Layer::Picker
      | Layer::Popover
      | Layer::Sheet => true,
    }
  }

  pub(crate) fn read(&self, thread: ThreadId) -> bool {
    self
      .model
      .threads()
      .get(&thread)
      .is_some_and(|data| data.viewed.is_some())
      && Status::of_thread(self, thread) == Status::Idle
  }

  fn read_file(&mut self) {
    let Some(file) = self.viewed() else {
      return;
    };

    let Some(thread) = file.thread else {
      return;
    };

    let command = Command::ReadFile {
      path: file.path.clone(),
      thread,
    };

    if !self.run(command) && self.file.body == FileBody::Loading {
      self.file.fail(OFFLINE);
    }
  }

  pub(crate) fn reading(&self) -> Option<Target> {
    let file = self.viewed()?;

    let position = file.top().and_then(|line| Position::new(line, None));

    Some(self.changed(&file.path)?.position(position))
  }

  pub(crate) fn rebind_key(&mut self, event: &KeyEvent) -> bool {
    let Some(rebind) = self.rebind else {
      return false;
    };

    let action = rebind.action();

    if event.key == Key::Escape {
      self.rebind = None;
      return true;
    }

    let refusal = match Chord::of(event) {
      Some(chord) => chord.refusal().ok_or(chord),
      None => Ok(Refusal::Shape),
    };

    match refusal {
      Ok(refusal) => self.rebind = Some(Rebind::Refused { action, refusal }),
      Err(chord) => self.bind(action, Binding::Key(chord)),
    }

    true
  }

  pub(crate) fn recall(&mut self, older: bool) -> bool {
    let Some(thread) = self.thread() else {
      return false;
    };

    let text = self.composed().text.text.as_str();

    let prompts = self
      .model
      .conversation(thread)
      .into_iter()
      .rev()
      .filter(|(_, run)| run.origin.is_user())
      .map(|(_, run)| run.prompt.as_str())
      .filter(|prompt| !prompt.trim().is_empty())
      .collect::<Vec<&str>>();

    let current = self
      .recalled
      .filter(|(recalled, index)| {
        *recalled == thread && prompts.get(*index) == Some(&text)
      })
      .map(|(_, index)| index);

    let next = match (current, older) {
      (None, true) if text.is_empty() => Some(0),
      (None, _) => return false,
      (Some(index), true) => Some(index + 1),
      (Some(index), false) => index.checked_sub(1),
    };

    let prompt = match next {
      None => String::new(),
      Some(index) => match prompts.get(index) {
        None => return current.is_some(),
        Some(prompt) => (*prompt).to_owned(),
      },
    };

    self.recalled = next.map(|index| (thread, index));

    self.composed_mut().text = TextEdit::new(prompt);

    true
  }

  pub(crate) fn receive(&mut self, message: Message, now: i64) {
    match message {
      Message::Connected(remote) => {
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(self.connection, Connection::Booting(_)) {
          self.sweep(now);
        }

        self.connection = Connection::Live(remote);
        self.sampled = None;

        self.drafts.retain(|key, _| match key {
          DraftKey::Answer(_)
          | DraftKey::Automation
          | DraftKey::Hero
          | DraftKey::Queued(_) => true,
          DraftKey::Thread(thread) => self.model.threads().contains_key(thread),
        });

        self.settle_edits();

        self
          .preferences
          .scopes
          .retain(|thread, _| self.model.threads().contains_key(thread));

        self.view();

        if self.preferences.inspector == Visibility::Shown {
          self.refresh();
        }

        self.deliver_link();
      }
      Message::Created { draft, thread } => {
        if self.draft_key() == draft {
          self.select(Selection::Thread(thread));
        }
      }
      Message::Disconnected => self.disconnected(Reason::Lost),
      Message::Error(error) => self.error = Some(error),
      Message::Failed(error) => {
        self.connection = Connection::Unreachable;
        self.error = Some(error);
      }
      Message::Harnesses(harnesses) => {
        self.builtins = harnesses;
        self.list_harnesses();
      }
      Message::Latest(Some(latest)) => {
        self.preferences.latest_release = Some(latest);
        self.updates = Updates::Checked;
      }
      Message::Latest(None) => self.updates = Updates::Idle,
      Message::Mismatch(skew) => self.disconnected(skew.into()),
      Message::Notification(Notification::Event(record)) => {
        self.record(&record, now);

        let deleted = match record.event {
          Event::ThreadDeleted { id } => self
            .model
            .threads()
            .get(&id)
            .map(|thread| (id, thread.project)),
          _ => None,
        };

        if let Err(error) = self.model.apply_at(&record.event, record.at) {
          self.error = Some(error.to_string());
        }

        if let Event::WorktreeAdded { thread, .. }
        | Event::WorktreeCancelled { thread }
        | Event::WorktreeFailed { thread, .. }
        | Event::WorktreeSetup { thread, .. } = record.event
        {
          self.tails.remove(&thread);
        }

        if matches!(record.event, Event::SettingChanged { .. }) {
          self.list_harnesses();
        }

        if let Some((thread, project)) = deleted {
          self.deleted(thread, project);
        }

        self.settle_answers();

        self.settle_edits();

        if let Event::ProjectRemoved { id } = record.event {
          self.removed(id);
        }

        if matches!(
          record.event,
          Event::ProjectRemoved { .. } | Event::ThreadDeleted { .. }
        ) {
          let model = &self.model;

          self.history.forget(|selection| selection.exists(model));
        }

        self.settle_dialog();

        if !self.batch.is_empty() {
          let visible = self.visible();

          self.batch.retain(|thread| visible.contains(&thread));
        }

        if let Event::CloneFinished { project, .. } = record.event
          && self.connection.remote().is_some()
        {
          if matches!(self.selection, Selection::None | Selection::Project(_))
            && self.composed().is_empty()
          {
            self.select(Selection::Project(project));
          } else {
            self.cloned.push(project);
          }
        }

        if self.selection == Selection::Inbox {
          self.settle_cursor();
        }

        if let Event::ThreadUnread { id } = record.event
          && let Some(run) = self.model.unread(id)
        {
          if [self.thread(), self.side_chat()].contains(&Some(id)) {
            self.viewing.insert(run);
          } else {
            self.viewing.remove(&run);
          }
        }

        self.view();

        let changed = match record.event {
          Event::RunDiffed { id, .. } => {
            self.model.runs().get(&id).map(|run| run.thread)
          }
          Event::ThreadRewound { thread, .. }
          | Event::WorktreeBranched { thread, .. }
          | Event::WorktreeChanged { thread, .. } => Some(thread),
          _ => None,
        };

        if self.preferences.inspector == Visibility::Shown
          && changed.is_some()
          && changed == self.thread()
        {
          self.refresh();
        }
      }
      Message::Notification(Notification::SetupTail(tail)) => {
        self.tails.insert(tail.thread, tail.lines);
      }
      Message::Notification(Notification::Tail(tail)) => {
        self.streams.insert(tail.run, tail.transcript);
      }
      Message::Notification(Notification::Update(update)) => {
        self
          .streams
          .entry(update.run)
          .or_default()
          .push(update.event);
      }
      Message::Permission { mode, permission } => {
        if self.consent == Consent::Asked(mode) {
          if permission.is_allowed() {
            self.consent = Consent::Unasked;
            self.preferences.notifications = mode;
          } else {
            self.consent = Consent::Refused(permission);
          }
        }
      }
      Message::Reply { command, result } => self.reply(command, result),
      Message::Select(selection) => self.select(selection),
      Message::Starting => {
        self.connection = Connection::Booting(Boot::Starting);
      }
      Message::Unsent {
        draft,
        error,
        prompt,
      } => self.unsent(draft, prompt, &error),
    }
  }

  pub(crate) fn recent(&self, section: Shelf) -> Vec<(ThreadId, Status)> {
    self
      .roots(section)
      .into_iter()
      .flat_map(|root| self.lineage(root))
      .collect()
  }

  fn record(&mut self, record: &Record, now: i64) {
    let event = &record.event;

    if let Event::RunCompleted { id, .. }
    | Event::RunFailed { id, .. }
    | Event::RunLimited { id, .. } = event
    {
      self.stopping.remove(id);
      self.streams.remove(id);
    }

    if let Event::SessionEnded { id } = event {
      self.ending.remove(id);
    }

    let at = record
      .at
      .map(i64::from)
      .or_else(|| self.connection.remote().map(|_| now));

    if let Some(at) = at {
      match event {
        Event::RunCompleted { id, .. }
        | Event::RunFailed { id, .. }
        | Event::RunLimited { id, .. } => {
          if let Some(timing) = self.timings.get_mut(id) {
            timing.ended = Some(at);
          }
        }
        Event::HarnessProbed { probe, .. }
          if probe.status != ProbeStatus::Checking =>
        {
          self.checked = Some(at);
        }
        Event::RunStarted { id, .. } => {
          self.timings.insert(
            *id,
            Timing {
              ended: None,
              started: at,
            },
          );
        }
        _ => {}
      }
    }

    if self.connection.remote().is_none() {
      return;
    }

    if let Event::ApprovalRequested { id, .. } = event {
      self.asked.insert(*id, now);
    }

    if let Some(alert) = Alert::new(&self.model, event) {
      let mode = self.preferences.notifications;

      if mode.sounds() {
        self.chimes.push(alert.sound);
      }

      if mode.notifies() && self.window == WindowFocus::Blurred {
        self.alerts.push(alert);
      }
    }
  }

  pub(crate) fn refresh(&mut self) {
    let Some(thread) = self.thread() else {
      return;
    };

    self.read_file();

    match self.source(thread) {
      Source::Files(files) => {
        self.diff.show(thread, self.diff_scope(thread), &files);

        if self.diff.collapsed() {
          self.diff.toggle_all();
        }
      }
      Source::NoTurns => self.diff.show(thread, Scope::Latest, &[]),
      Source::Remote(scope) => {
        let options = DiffOptions {
          scope,
          ..self.diff.options.clone()
        };

        if self.run(Command::Diff {
          options: options.clone(),
          thread,
        }) {
          self.diff.request(thread, options);
        } else {
          self.diff.options = options;
        }
      }
    }

    self.settle_review();
  }

  fn refuse_edit(&mut self, run: RunId, prompt: Prompt, error: &str) {
    let Some(thread) = self.model.runs().get(&run).map(|run| run.thread) else {
      self.error = Some(error.into());
      return;
    };

    let key = match self.edited(thread) {
      Some(other) if other != run => DraftKey::Thread(thread),
      _ => DraftKey::Queued(run),
    };

    self.unsent(key, prompt, error);
    self.settle_edits();
  }

  fn refused(&mut self, command: Command, error: String) {
    match command {
      Command::ArchiveThread { thread, .. }
      | Command::PinThread { thread, .. }
      | Command::SnoozeThread { thread, .. } => {
        self.undo = self
          .undo
          .take()
          .and_then(|(undo, at)| Some((undo.without(thread)?, at)));
        self.error = Some(error);
      }
      Command::Branches {
        thread: Some(thread),
        ..
      } => {
        if let Some(picker) = self.branch_picker_of(thread) {
          picker.listing = Listing::Failed;
        }

        self.error = Some(error);
      }
      Command::Branches {
        project,
        thread: None,
      } => {
        self.branches.insert(project, Listing::Failed);
        self.error = Some(error);
      }
      Command::Cancel { run } | Command::Stop { run } => {
        self.stopping.remove(&run);
        self.error = Some(error);
      }
      Command::Diff { options, thread } => {
        self.load_changes(thread, &options, None);
        self.diff.load(thread, &options, Err(&error));
        self.settle_review();
      }
      Command::EditRun {
        attachments,
        run,
        text,
      } => {
        let prompt = Prompt {
          attachments,
          fresh: false,
          text: text.to_string(),
        };

        self.refuse_edit(run, prompt, &error);
      }
      Command::EndSession { session } => {
        self.ending.remove(&session);
        self.error = Some(error);
      }
      Command::Files { project, thread } => {
        self.files.insert((project, thread), Listing::Failed);
        self.error = Some(error);
      }
      Command::Machine => self.machine = None,
      Command::ReadFile { path, thread } => {
        if self.file.shows(thread, &path) {
          self.file.fail(&error);
        }
      }
      Command::Refresh { .. } => {}
      Command::Resolve {
        approval,
        response: ApprovalResponse::Answered { text },
      } => {
        let answer = DraftKey::Answer(approval);

        let key = if self.draft_key() == answer {
          answer
        } else {
          self.asker(approval)
        };

        let prompt = Prompt {
          text,
          ..Prompt::default()
        };

        self.unsent(key, prompt, &error);
      }
      Command::Send {
        attachments,
        mode,
        text,
        thread,
        ..
      } => {
        let prompt = Prompt {
          attachments,
          fresh: mode == SendMode::Fresh,
          text: text.to_string(),
        };

        self.unsent(DraftKey::Thread(thread), prompt, &error);
      }
      Command::StartSideChat {
        attachments,
        text,
        thread,
      } => {
        self.error = Some(format!("Could not start a side chat: {error}"));

        let prompt = Prompt {
          attachments,
          fresh: false,
          text: format!("/side {text}").trim_end().into(),
        };

        self.give_back(DraftKey::Thread(thread), Draft::from(prompt));
      }
      Command::CancelClone { .. }
      | Command::CancelWorktree { .. }
      | Command::Cleanup
      | Command::CloneProject { .. }
      | Command::CloseThread { .. }
      | Command::Commit { .. }
      | Command::Configure { .. }
      | Command::ConfigureSettings { .. }
      | Command::CreateAutomation { .. }
      | Command::CreateBranch { .. }
      | Command::CreateProject { .. }
      | Command::CreateThread { .. }
      | Command::Delegate { .. }
      | Command::DeleteAutomation { .. }
      | Command::DeleteThread { .. }
      | Command::ForkThread { .. }
      | Command::Harnesses
      | Command::Message { .. }
      | Command::OpenAutomation { .. }
      | Command::OpenProject { .. }
      | Command::OpenScratch
      | Command::PauseAutomation { .. }
      | Command::Probe { .. }
      | Command::Pull { .. }
      | Command::Push { .. }
      | Command::RemoveProject { .. }
      | Command::RenameThread { .. }
      | Command::ReopenThread { .. }
      | Command::Resolve { .. }
      | Command::Resume { .. }
      | Command::ResumeLimited { .. }
      | Command::Rewind { .. }
      | Command::RunAutomation { .. }
      | Command::MarkUnread { .. }
      | Command::MoveRun { .. }
      | Command::SignIn { .. }
      | Command::SteerRun { .. }
      | Command::SwitchBranch { .. }
      | Command::UpdateAutomation { .. }
      | Command::ViewThread { .. } => self.error = Some(error),
    }
  }

  pub(crate) fn relative(
    &self,
    thread: Option<ThreadId>,
    path: &Utf8Path,
  ) -> Utf8PathBuf {
    thread
      .and_then(|thread| self.model.threads().get(&thread))
      .and_then(|thread| path.strip_prefix(&thread.worktree).ok())
      .unwrap_or(path)
      .into()
  }

  pub(crate) fn removable(&self, project: ProjectId) -> bool {
    self.model.projects().contains_key(&project)
      && !self
        .model
        .threads_of(project)
        .any(|(id, _)| self.model.running(id).is_some())
  }

  pub(crate) fn remove_comment(&mut self, id: ReviewCommentId) {
    let Some(thread) = self.thread() else {
      return;
    };

    self.review_mut(thread).remove(id);

    self.settle_review();
  }

  fn removed(&mut self, project: ProjectId) {
    if self.preferences.project_scope == Some(project) {
      self.preferences.project_scope = None;
    }

    if self.automation_draft.destination == Destination::Project(project) {
      self.automation_draft.destination = Destination::Latest;
    }

    if self.settings_project == Some(project) {
      self.settings_project = None;
    }

    self.preferences.collapsed_projects.remove(&project);

    self.cloned.retain(|cloned| *cloned != project);

    if self.selection == Selection::Project(project) {
      self.select(Selection::None);
    }
  }

  pub(crate) fn rename(&mut self, thread: ThreadId, place: Place, tx: &mut Tx) {
    let Some(title) = self
      .model
      .threads()
      .get(&thread)
      .map(|thread| thread.title.clone())
    else {
      return;
    };

    let len = title.len();

    let mut title = TextEdit::new(title);

    title.set_selection(0, len);

    let back = tx
      .focused()
      .filter(|key| *key != "rename")
      .map(|key| (key.to_owned(), tx.focus_visible()));

    self.renaming = Some(Rename {
      back,
      place,
      thread,
      title,
    });

    tx.focus_when_shown("rename", true);
  }

  pub(crate) fn renaming(
    &self,
    thread: ThreadId,
    place: Place,
  ) -> Option<&TextEdit> {
    self
      .renaming
      .as_ref()
      .filter(|rename| rename.thread == thread && rename.place == place)
      .map(|rename| &rename.title)
  }

  pub(crate) fn replace_draft(&mut self) {
    if let Some(Linked::Waiting(prompt)) = self.linked.take() {
      self.drafts.remove(&self.draft_key());

      self.place_prompt(prompt);
    }
  }

  fn reply(&mut self, command: Command, result: Result<Response, String>) {
    let report = self.outcome.as_mut().and_then(|outcome| {
      outcome
        .settle(&command, result.as_ref().err())
        .then(|| outcome.report())
    });

    self.outcome.take_if(|outcome| outcome.finished());

    let settled =
      self.settle(&command, result.as_ref().err().map(String::as_str));

    let response = match result {
      Err(error) => {
        if settled == Settled::NotMine {
          self.refused(command, error);
        }

        if let Some(report) = report {
          self.error = report;
        }

        return;
      }
      Ok(response) => response,
    };

    match (command, response) {
      (
        Command::Branches { project, thread },
        Response::Branches {
          branches,
          current,
          default,
          occupied,
        },
      ) => {
        let listing = Listing::Ready(Branches {
          current,
          default,
          names: branches,
          occupied,
        });

        match thread {
          Some(thread) => {
            if let Some(picker) = self.branch_picker_of(thread) {
              picker.listing = listing;
            }
          }
          None => {
            self.branches.insert(project, listing);
          }
        }
      }
      (
        Command::CreateBranch { thread, .. }
        | Command::SwitchBranch { thread, .. },
        _,
      ) => {
        if let Some(thread) = self.model.threads().get(&thread) {
          self.branches.remove(&thread.project);
        }
      }
      (Command::Diff { options, thread }, Response::Diff { files }) => {
        self.load_changes(thread, &options, Some(&files));
        self.diff.load(thread, &options, Ok(&files));
        self.settle_review();
      }
      (Command::Files { project, thread }, Response::Files { files }) => {
        self.files.insert((project, thread), Listing::Ready(files));
      }
      (Command::Machine, Response::Machine { machine }) => {
        self.machine = Some(machine);
      }
      (
        Command::ReadFile { path, thread },
        Response::File { contents, size },
      ) => {
        if self.file.shows(thread, &path) {
          self.file.load(contents, size);
        }

        self.settle_review();
      }
      (
        Command::StartSideChat { thread, .. },
        Response::ThreadCreated { thread: side },
      ) => {
        self.sides.insert(thread, side);
        self.view();
      }
      (
        _,
        Response::AutomationOpened { thread }
        | Response::AutomationTriggered { thread, .. }
        | Response::ThreadCreated { thread },
      ) => self.select(Selection::Thread(thread)),
      (_, Response::ProjectOpened { project }) => {
        self.select(Selection::Project(project));
      }
      _ => {}
    }
  }

  fn request(&mut self, request: Request) -> bool {
    let remote = match &self.connection {
      Connection::Booting(_) | Connection::Offline { .. } => return false,
      Connection::Live(remote) => remote,
      Connection::Pending | Connection::Unreachable => {
        self.error = Some(OFFLINE.into());
        return false;
      }
    };

    observer::notify(|| request.name());

    remote.request(request, self.outbox());

    true
  }

  pub(crate) fn resets(&self, thread: ThreadId) -> Option<i64> {
    let (_, limit) = self.model.limit(thread)?;

    limit.at().map(i64::from)
  }

  pub(crate) fn resize_inspector(&mut self, width: f32, window: f32) {
    self.preferences.inspector_width = width;
    self.preferences.inspector_width = self.fit_inspector(window);
  }

  pub(crate) fn resize_sidebar(&mut self, width: f32, window: f32) {
    if width < sidebar::MIN_WIDTH * sidebar::COLLAPSE {
      self.resizing = None;
      self.preferences.sidebar = Visibility::Hidden;
      return;
    }

    self.preferences.sidebar_width = width;
    self.preferences.sidebar_width = self.fit_sidebar(window);
  }

  pub(crate) fn resize_terminal(&mut self, id: u32, width: f32, height: f32) {
    if let Some(drawer) = self.drawer_mut() {
      let cell = drawer.cell;

      if let Some(terminal) = drawer.terminal_mut(id) {
        terminal.resize([width, height], cell);
      }
    }
  }

  pub(crate) fn resolve(
    &mut self,
    approval: ApprovalId,
    response: ApprovalResponse,
  ) {
    self.run(Command::Resolve { approval, response });
  }

  pub(crate) fn respond(&mut self, kind: ApprovalOptionKind) -> bool {
    let Some(id) = self.approval() else {
      return false;
    };

    let option = self.model.approvals()[&id]
      .options
      .iter()
      .find(|option| option.kind == kind)
      .map(|option| option.id.clone());

    let Some(option) = option else {
      return false;
    };

    self.resolve(id, ApprovalResponse::Selected { option });

    true
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn restore(&mut self, path: Utf8PathBuf) {
    match Preferences::load(&path, &self.preferences) {
      Ok(Some(preferences)) => {
        self.diff.configure(&preferences);
        self.file.configure(&preferences);
        self.preferences = preferences;
      }
      Ok(None) => {}
      Err(error) => self.error = Some(error.to_string()),
    }

    if let Err(error) = self.gallery.load(&path.with_file_name("themes")) {
      self.error.get_or_insert(error.to_string());
    }

    self.preferences_saved = Some((path, self.preferences.clone()));
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn restore_drafts(&mut self, path: Utf8PathBuf) {
    match Drafts::load(&path, &Drafts::of(self)) {
      Ok(Some(drafts)) => drafts.apply(self),
      Ok(None) => {}
      Err(error) => self.error = Some(error.to_string()),
    }

    self.drafts_saved = Some((path, Drafts::of(self)));
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn restore_keymap(&mut self, path: Utf8PathBuf) {
    let (keymap, problems) = Keymap::load(&path);

    self.keymap = keymap;

    self.keymap_problems = problems;

    self.keymap_saved = Some((path, self.keymap.clone()));
  }

  fn resume_comment(&mut self, tx: &mut Tx) {
    self.settle_review();

    let writing = self
      .thread()
      .and_then(|thread| self.review(thread).writing.as_ref());

    if let Some(id) = writing.map(|writing| writing.id) {
      self.diff.unfold(id);

      tx.focus_when_shown(comment::FIELD, false);
    }
  }

  pub(crate) fn retry(&mut self, run: RunId) {
    let Some(data) = self.model.runs().get(&run) else {
      return;
    };

    let prompt = Prompt {
      attachments: data.attachments.clone(),
      fresh: data.fresh,
      text: data.prompt.clone(),
    };

    if self.running(data.thread).is_some() {
      return;
    }

    self.send(prompt, false);
  }

  fn reveal(&mut self, hit: Option<Hit>, tx: &mut Tx) {
    let Some(find) = self.find_mut() else {
      return;
    };

    let Some(hit) = hit else {
      find.current = None;
      return;
    };

    find.current = Some(hit.spot.clone());

    let searched = find.searched;

    match searched {
      Searched::Diff => self.diff.seek(&hit, tx),
      Searched::Terminal(id) => {
        if let Some(terminal) = self.terminal_mut(id) {
          terminal.seek(&hit);
        }
      }
      Searched::Thread => {
        self.expanded.extend(hit.opens);

        tx.release_stick_bottom("transcript");

        tx.scroll_center_unless_visible_in("transcript", Find::CURRENT);
      }
    }
  }

  fn reveal_comment(&mut self, tx: &mut Tx) {
    if self.diff.pending.is_none()
      && let Some(id) = self.diff.target.take()
    {
      self.diff.reveal(id, tx);
    }

    self.file.seek(tx);
  }

  pub(crate) fn review(&self, thread: ThreadId) -> &Review {
    &self
      .drafts
      .get(&DraftKey::Thread(thread))
      .unwrap_or_else(|| Draft::empty())
      .review
  }

  pub(crate) fn review_mut(&mut self, thread: ThreadId) -> &mut Review {
    &mut self
      .drafts
      .entry(DraftKey::Thread(thread))
      .or_default()
      .review
  }

  fn revisit(&mut self) {
    let followed = |thread: &ThreadId| {
      self.model.in_checkout(*thread)
        || (self.preferences.details == Visibility::Shown
          && self
            .model
            .threads()
            .get(thread)
            .is_some_and(|thread| thread.pull_request.is_some()))
    };

    if self.connection.remote().is_some()
      && let Some(thread) = self.thread().filter(followed)
    {
      self.run(Command::Refresh { thread });
    }
  }

  pub(crate) fn rewind(&mut self, run: RunId, files: bool, tx: &mut Tx) {
    self.dialog = None;

    let Some((attachments, fresh, prompt)) = self
      .model
      .runs()
      .get(&run)
      .map(|run| (run.attachments.clone(), run.fresh, run.prompt.clone()))
    else {
      return;
    };

    if self.run(Command::Rewind { files, run }) {
      let draft = self.composed_mut();
      draft.attachments.splice(0..0, attachments);
      draft.fresh |= fresh;
      self.prefill(&prompt);
      tx.focus("composer", false);
    }
  }

  fn roots(&self, section: Shelf) -> Vec<ThreadId> {
    let threads = self.model.threads();

    let mut roots = threads
      .iter()
      .filter(|(_, thread)| {
        Shelf::of(thread) == Some(section)
          && self
            .scoped()
            .is_none_or(|project| thread.project == project)
          && !self.nested(thread)
      })
      .map(|(id, _)| *id)
      .collect::<Vec<ThreadId>>();

    if section == Shelf::Snoozed {
      roots.sort_by_key(|thread| threads[thread].snoozed());
    } else {
      roots.sort_by_cached_key(|thread| {
        (
          Reverse(threads[thread].pinned()),
          Reverse(self.active_at(*thread)),
        )
      });
    }

    roots
  }

  pub(crate) fn row_threads(&self) -> Vec<ThreadId> {
    self
      .rows()
      .into_iter()
      .filter_map(|row| match row {
        Row::Project { .. } => None,
        Row::Thread(thread, _) => Some(thread),
      })
      .collect()
  }

  pub(crate) fn rows(&self) -> Vec<Row> {
    let thread = |(thread, status)| Row::Thread(thread, status);

    if self.preferences.grouping == Grouping::Flat {
      return self.recent(Shelf::Active).into_iter().map(thread).collect();
    }

    let threads = self.model.threads();

    let (pinned, roots) = self
      .roots(Shelf::Active)
      .into_iter()
      .partition::<Vec<ThreadId>, _>(|root| threads[root].pinned());

    let mut projects = Vec::<(ProjectId, Vec<(ThreadId, Status)>)>::new();

    for root in roots {
      let project = threads[&root].project;

      let lineage = self.lineage(root);

      match projects.iter_mut().find(|(id, _)| *id == project) {
        Some((_, rows)) => rows.extend(lineage),
        None => projects.push((project, lineage)),
      }
    }

    pinned
      .into_iter()
      .flat_map(|root| self.lineage(root))
      .map(thread)
      .chain(projects.into_iter().flat_map(|(id, rows)| {
        let collapsed = self.preferences.collapsed_projects.contains(&id);

        let (shown, hidden) = rows
          .into_iter()
          .partition::<Vec<(ThreadId, Status)>, _>(|(thread, _)| {
            !collapsed || self.selection == Selection::Thread(*thread)
          });

        std::iter::once(Row::Project {
          collapsed,
          hidden: hidden.into_iter().map(|(_, status)| status).collect(),
          id,
        })
        .chain(shown.into_iter().map(thread))
      }))
      .collect()
  }

  pub(crate) fn run(&mut self, command: Command) -> bool {
    self.request(Request::Command(command))
  }

  pub(crate) fn run_in_terminal(&mut self, command: &str) -> Option<u32> {
    let id = self.show_terminal()?;

    self.terminal_mut(id)?.run(command);

    Some(id)
  }

  pub(crate) fn running(&self, thread: ThreadId) -> Option<RunId> {
    self.model.running(thread).map(|(id, _)| id)
  }

  fn sample(&mut self, now: i64) -> Option<Duration> {
    if self.frame.narrow()
      || self.preferences.details == Visibility::Hidden
      || self.thread().is_none()
      || self.connection.remote().is_none()
    {
      return None;
    }

    let elapsed = self
      .sampled
      .map(|sampled| now - sampled)
      .filter(|elapsed| (0..Self::SAMPLE_INTERVAL).contains(elapsed));

    if elapsed.is_none() {
      self.sampled = Some(now);
      self.run(Command::Machine);
    }

    let left = Self::SAMPLE_INTERVAL - elapsed.unwrap_or_default();

    Some(Duration::from_millis(left.unsigned_abs()))
  }

  pub(crate) fn save_comment(&mut self, tx: &mut Tx) {
    let Some(thread) = self.thread() else {
      return;
    };

    if self.review_mut(thread).save() {
      self.settle_review();

      tx.focus("inspector-files", false);
    }
  }

  pub(crate) fn save_defaults(&mut self) {
    let unsaved = self.unsaved();
    self.configure_settings(unsaved);
  }

  pub(crate) fn save_instance(&mut self) {
    let Some(info) = self.selected_provider().cloned() else {
      return;
    };

    let text_model = self.model.settings().text_model(None, &info.name);

    let Some(instance) = self.instance.get_mut(&info.name) else {
      return;
    };

    if !instance.phase.editable() {
      return;
    }

    match instance.changes(&info, text_model.as_deref()) {
      Ok(changes) => {
        instance.phase = FormPhase::Editing;

        if changes.is_empty() {
          return;
        }

        let command = Command::ConfigureSettings {
          changes: changes.clone(),
        };

        if self.configure_settings(changes)
          && let Some(instance) = self.instance.get_mut(&info.name)
        {
          instance.phase = FormPhase::Sent(command);
        }
      }
      Err(error) => instance.phase = FormPhase::Refused(error),
    }
  }

  pub(crate) fn save_mcp_server(&mut self) {
    let servers = self.model.settings().mcp_servers();

    let Some(Dialog::McpServer(form)) = &mut self.dialog else {
      return;
    };

    if !form.instance.phase.editable() {
      return;
    }

    match form.changes(&servers) {
      Ok(changes) if changes.is_empty() => self.dialog = None,
      Ok(changes) => {
        form.instance.phase = FormPhase::Editing;

        let command = Command::ConfigureSettings {
          changes: changes.clone(),
        };

        if self.configure_settings(changes) {
          self.sent(command);
        }
      }
      Err(error) => form.instance.phase = FormPhase::Refused(error),
    }
  }

  pub(crate) fn scope(&self) -> Option<(ProjectId, Option<ThreadId>)> {
    Some((self.project()?, self.thread()))
  }

  pub(crate) fn scope_sidebar(&mut self, project: Option<ProjectId>) {
    self.preferences.project_scope = project;
  }

  pub(crate) fn scoped(&self) -> Option<ProjectId> {
    self
      .preferences
      .project_scope
      .filter(|project| self.model.projects().contains_key(project))
  }

  pub(crate) fn search(&mut self, tx: &mut Tx) {
    let mut hits = self.hits().into_iter();

    let hit = match self.find().map(|find| find.searched) {
      Some(Searched::Terminal(_)) => hits.next_back(),
      Some(Searched::Diff | Searched::Thread) | None => hits.next(),
    };

    self.reveal(hit, tx);
  }

  pub(crate) fn search_messages(&mut self) {
    let Some(mut palette) = self.palette.take() else {
      return;
    };

    palette.mentions =
      if let Some(query) = palette.searched().map(str::to_owned) {
        let listed = self
          .model
          .threads()
          .iter()
          .filter(|(_, thread)| self.titled(&palette, thread))
          .map(|(id, _)| *id)
          .collect::<HashSet<ThreadId>>();

        palette
          .passages
          .get_or_insert_with(|| Passages::new(transcript::said(self)))
          .search(&query, &listed)
      } else {
        Vec::new()
      };

    self.palette = Some(palette);
  }

  pub(crate) fn seek(&mut self, forward: bool, tx: &mut Tx) {
    let hits = self.hits();

    let len = hits.len();

    let at = self
      .find()
      .and_then(|find| find.current.as_ref())
      .and_then(|spot| hits.iter().position(|hit| hit.spot == *spot));

    let next = match (at, forward) {
      (Some(at), true) => (at + 1) % len,
      (Some(at), false) => (at + len - 1) % len,
      (None, true) => 0,
      (None, false) => len.saturating_sub(1),
    };

    self.reveal(hits.into_iter().nth(next), tx);
  }

  pub(crate) fn select(&mut self, selection: Selection) {
    self.history.visit(self.selection, selection);

    self.show(selection);
  }

  pub(crate) fn select_lines(&mut self, lines: Option<LineRange>, tx: &mut Tx) {
    let Some(thread) = self.thread() else {
      return;
    };

    match self.surface() {
      Some(Surface::Diff) => self.diff.state.set_cursor(None),
      Some(Surface::File) => {
        self.file.state.set_cursor(None);

        self.file.mark(None);
      }
      None => {}
    }

    match lines {
      Some(lines) => self.comment_on(lines, tx),
      None if self.review(thread).busy() => self.resume_comment(tx),
      None => self.cancel_comment(tx),
    }
  }

  pub(crate) fn select_provider(&mut self, harness: HarnessName) {
    if self.provider.as_ref() != Some(&harness) {
      self.instance.clear();
    }

    self.provider = Some(harness);
  }

  fn selected(&self) -> Option<(HarnessName, String)> {
    let (options, config) = self.options();

    let option = Category::Model.find(options)?;

    Some((self.active(), option.chosen(&config).into()))
  }

  pub(crate) fn selected_provider(&self) -> Option<&HarnessInfo> {
    self
      .provider
      .as_ref()
      .and_then(|provider| {
        self.harnesses.iter().find(|info| info.name == *provider)
      })
      .or_else(|| self.harnesses.first())
  }

  pub(crate) fn send(&mut self, prompt: Prompt, steer: bool) -> bool {
    let text = match prompt.text.parse::<PromptText>() {
      Ok(text) => text,
      Err(error) => {
        self.error = Some(Self::unsent_notice(&error));
        return false;
      }
    };

    let mode = if prompt.fresh {
      SendMode::Fresh
    } else if steer {
      SendMode::Steer
    } else {
      SendMode::Queue
    };

    let harness = self.active();

    match self.selection {
      Selection::Automations | Selection::None | Selection::Project(_) => {
        let Some(project) = self.project() else {
          return false;
        };

        self.request(Request::Create(NewThread {
          config: self.choices().config(&harness),
          draft: self.draft_key(),
          harness,
          placement: self.placement(project),
          project,
          prompt,
        }))
      }
      Selection::Inbox => false,
      Selection::Thread(thread) => self.run(Command::Send {
        attachments: prompt.attachments,
        harness: Some(harness),
        mode,
        text,
        thread,
      }),
    }
  }

  fn send_commit(
    &mut self,
    branch: Option<String>,
    files: Option<Vec<String>>,
    message: Option<String>,
    publish: Publish,
    thread: ThreadId,
  ) {
    let command = Command::Commit {
      branch,
      files,
      message,
      publish,
      thread,
    };

    if self.run(command.clone())
      && let Some(dialog) = self.commit_dialog_of(thread)
    {
      dialog.phase = FormPhase::Sent(command);
    }
  }

  pub(crate) fn sendable(&self) -> bool {
    let draft = self.composed();

    if self.answering().is_some() || self.selection == Selection::Automations {
      !draft.text.text.trim().is_empty()
    } else {
      draft.has_message()
    }
  }

  fn sent(&mut self, command: Command) {
    if let Some(phase) = self.dialog.as_mut().and_then(Dialog::phase_mut) {
      *phase = FormPhase::Sent(command);
    }
  }

  fn settle(&mut self, command: &Command, refusal: Option<&str>) -> Settled {
    let settled = self
      .dialog
      .as_mut()
      .map_or(Settled::NotMine, |dialog| dialog.settle(command, refusal));

    match settled {
      Settled::Close => {
        if let Some(Dialog::AddProvider(AddProvider {
          step: AddStep::Config(harness),
          ..
        })) = self.dialog.take()
        {
          self.provider = Some(harness);
          self.instance.clear();
        }

        return settled;
      }
      Settled::NotMine => {}
      Settled::Stay => return settled,
    }

    let settled = self
      .selected_provider()
      .map(|info| info.name.clone())
      .and_then(|harness| self.instance.get_mut(&harness))
      .map_or(Settled::NotMine, |instance| {
        instance.settle(command, refusal)
      });

    if settled != Settled::NotMine {
      return settled;
    }

    let Some(picker) = self.branch_picker_mut() else {
      return settled;
    };

    let settled = picker.phase.settle(command, refusal);

    match settled {
      Settled::Close => {
        let commit = picker.intent == BranchIntent::Commit;

        self.popover = None;

        if commit && let Command::CreateBranch { branch, thread } = command {
          self.send_commit(
            Some(branch.clone()),
            None,
            None,
            Publish::Commit,
            *thread,
          );
        }
      }
      Settled::NotMine => {}
      Settled::Stay => self.error = picker.phase.dismiss(),
    }

    settled
  }

  fn settle_answers(&mut self) {
    let settled = self
      .drafts
      .keys()
      .filter_map(|key| match key {
        DraftKey::Answer(id) => Some(*id),
        DraftKey::Automation
        | DraftKey::Hero
        | DraftKey::Queued(_)
        | DraftKey::Thread(_) => None,
      })
      .filter(|id| {
        self
          .model
          .approvals()
          .get(id)
          .is_some_and(|approval| approval.state != ApprovalState::Pending)
      })
      .collect::<Vec<ApprovalId>>();

    for id in settled {
      if let Some(draft) = self.drafts.remove(&DraftKey::Answer(id)) {
        self.give_back(self.asker(id), draft);
      }
    }
  }

  fn settle_cursor(&mut self) {
    let waiting = self.waiting();

    let next = match self.cursor {
      Some(cursor) if waiting.contains(&cursor) => return,
      Some(cursor) => waiting
        .iter()
        .find(|thread| **thread < cursor)
        .or(waiting.last()),
      None => waiting.first(),
    };

    self.cursor = next.copied();
  }

  fn settle_dialog(&mut self) {
    if self
      .dialog
      .as_ref()
      .is_some_and(|dialog| !dialog.stands(self))
    {
      self.dialog = None;
    }
  }

  fn settle_edits(&mut self) {
    let settled = self
      .drafts
      .keys()
      .filter_map(|key| match key {
        DraftKey::Queued(run) => Some((*run, self.model.runs().get(run))),
        DraftKey::Answer(_)
        | DraftKey::Automation
        | DraftKey::Hero
        | DraftKey::Thread(_) => None,
      })
      .filter(|(_, run)| run.is_none_or(|run| run.state != RunState::Queued))
      .map(|(id, run)| (id, run.map(|run| run.thread)))
      .collect::<Vec<(RunId, Option<ThreadId>)>>();

    for (run, thread) in settled {
      if let Some(draft) = self.drafts.remove(&DraftKey::Queued(run))
        && let Some(thread) = thread
      {
        self.give_back(DraftKey::Thread(thread), draft);
      }
    }
  }

  fn settle_find(&mut self) {
    if self.find().is_none() {
      self.find = None;
    }
  }

  fn settle_popover(&mut self) {
    if self.popover().is_none() {
      self.popover = None;
    }
  }

  pub(crate) fn settle_review(&mut self) {
    let Some(thread) = self.thread() else {
      return;
    };

    let mut empty = Review::default();

    let review = self
      .drafts
      .get_mut(&DraftKey::Thread(thread))
      .map_or(&mut empty, |draft| &mut draft.review);

    self.diff.place(thread, review);

    if self.file.thread == Some(thread) {
      self.file.place(review);
    }
  }

  pub(crate) fn setup(&mut self, waker: Waker) {
    self.thumbnails = Thumbnails::new(waker.clone());

    if let Some(Modal::Viewer(Viewer {
      player: Some(player),
      ..
    })) = &self.modal
    {
      player.set_waker(waker.clone());
    }

    self.waker = Some(waker);

    if self.mode == Mode::Scene {
      #[cfg(not(target_arch = "wasm32"))]
      if let Ok(theme) = env::var("MIKAGE_THEME") {
        match self.gallery.skin(&theme) {
          Some(_) => self.choose_theme(&theme, None),
          None => self.error = Some(format!("no theme called `{theme}`")),
        }
      }

      return;
    }

    self.editors = Editor::installed();

    #[cfg(not(target_arch = "wasm32"))]
    match Preferences::path() {
      Ok(path) => self.restore(path),
      Err(error) => self.error = Some(error.to_string()),
    }

    #[cfg(not(target_arch = "wasm32"))]
    match KeymapFile::path() {
      Ok(path) => self.restore_keymap(path),
      Err(error) => self.error = Some(error.to_string()),
    }

    self.connection = Connection::Booting(Boot::Connecting);
    self.launched = unix_ms();

    let outbox = self.outbox();

    #[cfg(target_arch = "wasm32")]
    Demo::start(outbox);

    #[cfg(not(target_arch = "wasm32"))]
    if env::var_os("MIKAGE_DEMO").is_some() {
      Demo::start(outbox);
    } else {
      match Attachments::load() {
        Ok(attachments) => self.attachments = Some(attachments),
        Err(error) => self.error = Some(error.to_string()),
      }

      match Drafts::path() {
        Ok(path) => self.restore_drafts(path),
        Err(error) => self.error = Some(error.to_string()),
      }

      match Folders::locate() {
        Ok(folders) => self.folders = Some(folders),
        Err(error) => self.error = Some(error.to_string()),
      }

      match Install::locate() {
        Ok(install) => self.install = install,
        Err(error) => self.error = Some(error.to_string()),
      }

      self.releases = Some(Arc::new(Github::default()));

      Backend { outbox }.start();
    }
  }

  pub(crate) fn shift(&self, run: RunId, down: bool) -> Option<Command> {
    let thread = self.model.runs().get(&run)?.thread;

    let queued = self.queued(thread);

    let index = queued.iter().position(|(id, _)| *id == run)?;

    let steer = queued[index].1.steer;

    let peer = |index: usize| {
      queued
        .get(index)
        .filter(|(_, run)| run.steer == steer)
        .map(|(id, _)| *id)
    };

    let before = if down {
      peer(index + 1)?;
      peer(index + 2)
    } else {
      Some(peer(index.checked_sub(1)?)?)
    };

    Some(Command::MoveRun { before, run })
  }

  fn show(&mut self, selection: Selection) {
    for thread in [self.thread(), self.side_chat()].into_iter().flatten() {
      if let Some(run) = self.model.unread(thread) {
        self.viewing.remove(&run);
      }
    }

    self.batch.clear();
    self.card = Card::Hidden;
    self.placement.clear();
    self.frame = self.frame.put_away();
    self.find = None;
    self.cursor = None;
    self.popover = None;
    self.linked = None;
    self.context_hint.reset();

    if self.composed().is_empty() {
      self.drafts.remove(&self.draft_key());
    }

    self.selection = selection;

    if let Selection::Project(project) = selection {
      self.cloned.retain(|cloned| *cloned != project);
    }

    self
      .sides
      .retain(|_, side| Selection::Thread(*side) != selection);

    self.settle_dialog();

    if self.selection == Selection::Inbox {
      self.settle_cursor();
    }

    observer::notify(|| selection.name().into());

    #[cfg(not(target_arch = "wasm32"))]
    self.flush_drafts();

    if let Some(project) = self.hero() {
      self.branches.remove(&project);
    }

    if self.preferences.inspector == Visibility::Shown {
      self.refresh();
    }

    self.revisit();

    self.view();
  }

  pub(crate) fn show_diff(&mut self) {
    self.diff.tab = Visibility::Shown;

    self.front = Surface::Diff;

    self.refresh();
  }

  pub(crate) fn show_surface(&mut self, surface: Surface) {
    match surface {
      Surface::Diff => self.show_diff(),
      Surface::File => self.front = Surface::File,
    }
  }

  pub(crate) fn show_terminal(&mut self) -> Option<u32> {
    let thread = self.thread()?;

    match self.drawers.get(&thread) {
      Some(drawer) if drawer.visibility == Visibility::Shown => {
        Some(drawer.active)
      }
      _ => self.toggle_terminal(),
    }
  }

  pub(crate) fn show_test_files(&mut self, test_files: Visibility) {
    self.preferences.test_files = test_files;

    self.diff.configure(&self.preferences);

    self.settle_review();
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn shrink(&mut self, attachment: Attachment) -> Attachment {
    let Some(attachments) = &self.attachments else {
      return attachment;
    };

    let Some(shrunk) = Shrunk::read(&attachment, Attachment::IMAGE) else {
      return attachment;
    };

    let staged = self.composed().attachments.iter().find(|staged| {
      staged.name() == shrunk.name
        && std::fs::read(staged.path())
          .is_ok_and(|contents| contents == shrunk.contents)
    });

    if let Some(staged) = staged {
      return staged.clone();
    }

    match attachments.save(&shrunk.name, &shrunk.contents) {
      Ok(attachment) => attachment,
      Err(error) => {
        self.error = Some(error.to_string());
        attachment
      }
    }
  }

  pub(crate) fn side_chat(&self) -> Option<ThreadId> {
    self
      .thread()
      .and_then(|thread| self.sides.get(&thread).copied())
      .filter(|side| self.model.threads().contains_key(side))
  }

  pub(crate) fn sign_in(&mut self, harness: HarnessName, method: String) {
    self.run(Command::SignIn { harness, method });
  }

  pub(crate) fn snooze_custom(&mut self, threads: Vec<ThreadId>, tx: &mut Tx) {
    self.dialog = Some(Dialog::Snooze(SnoozeForm::new(
      threads,
      self.clock.now(),
      self.clock.offset,
    )));

    tx.focus_when_shown("snooze-date", false);
  }

  pub(crate) fn snooze_until(&mut self) {
    let Some(Dialog::Snooze(form)) = &mut self.dialog else {
      return;
    };

    let Some(until) = form.until(self.clock.now(), self.clock.offset) else {
      form.phase = FormPhase::Refused(SnoozeForm::ERROR.into());
      return;
    };

    let threads = mem::take(&mut form.threads);

    self.dialog = None;

    self.bulk(Bulk::Snooze, &threads, Some(until));
  }

  pub(crate) fn source(&self, thread: ThreadId) -> Source {
    match self.diff_scope(thread) {
      Scope::Changes => Source::Remote(DiffScope::Changes),
      Scope::Latest => {
        self.turns(thread).last().map_or(Source::NoTurns, |run| {
          Source::Remote(DiffScope::Turn { run: *run })
        })
      }
      Scope::Tool { index, run } => Source::Files(
        self
          .model
          .threads()
          .get(&thread)
          .zip(self.tool(run, index))
          .map_or_default(|(thread, content)| {
            Change::files(content, &thread.worktree)
          }),
      ),
      Scope::Turn { run } => Source::Remote(DiffScope::Turn { run }),
      Scope::Uncommitted => Source::Remote(DiffScope::Uncommitted),
    }
  }

  pub(crate) fn start_scratch(&mut self) {
    match self.model.scratch() {
      Some(project) => self.select(Selection::Project(project)),
      None => {
        self.request(Request::Scratch { select: true });
      }
    }
  }

  pub(crate) fn start_side_chat(&mut self, question: &str) {
    let Some(thread) = self.thread() else {
      return;
    };

    let source = self
      .sides
      .iter()
      .find(|(_, side)| **side == thread)
      .map_or(thread, |(source, _)| *source);

    let text = match question.parse::<PromptText>() {
      Ok(text) => text,
      Err(error) => {
        self.error = Some(Self::unsent_notice(&error));
        return;
      }
    };

    let started = self.run(Command::StartSideChat {
      attachments: self.composed().attachments.clone(),
      text,
      thread: source,
    });

    if !started {
      return;
    }

    let draft = self.composed_mut();

    let focused = draft.text.focused;

    draft.attachments.clear();
    draft.text = TextEdit::default();
    draft.text.focused = focused;
  }

  pub(crate) fn steering(&self, run: &Run) -> bool {
    run.state == RunState::Queued && run.steer && !self.paused(run.thread)
  }

  pub(crate) fn step_viewer(&mut self, forward: bool) {
    if let Some(Modal::Viewer(viewer)) = &mut self.modal {
      viewer.step(forward, self.waker.as_ref());
    }
  }

  pub(crate) fn stop(&mut self, run: RunId, now: i64) {
    if self.stopping(run, now) {
      return;
    }

    if self.run(Command::Stop { run }) {
      self.stopping.insert(run, now);
    }
  }

  pub(crate) fn stopping(&self, run: RunId, now: i64) -> bool {
    self
      .stopping
      .get(&run)
      .is_some_and(|at| now - at < STOP_TIMEOUT)
  }

  pub(crate) fn submit(&mut self, alternate: bool, tx: &mut Tx) {
    if !self.sendable() {
      return;
    }

    let text = self.composed().text.text.trim().to_owned();

    if let Some(run) = self.editing() {
      self.update_queued(run, &text);
      return;
    }

    if let Some(approval) = self.answering() {
      let answered = self.run(Command::Resolve {
        approval,
        response: ApprovalResponse::Answered { text },
      });

      if answered {
        self.composed_mut().text = TextEdit::default();
      }

      return;
    }

    if let Some((builtin, argument)) = Builtin::parse(&text, self) {
      builtin.run(argument, self, tx);
      return;
    }

    let text = if self.selection == Selection::Automations {
      AutomationDraft::setup(&text, &self.active(), &self.options().1)
    } else {
      self.composed().review.prompt(&text)
    };

    let prompt = Prompt {
      attachments: self.composed().attachments.clone(),
      fresh: self.fresh(),
      text,
    };

    let running = self
      .thread()
      .and_then(|thread| self.running(thread))
      .is_some();

    let steer = running && self.follow_up(alternate) == FollowUp::Steer;

    if !self.send(prompt, steer) {
      return;
    }

    self.skipped.extend(
      self
        .thread()
        .and_then(|thread| self.model.suggestion(thread))
        .map(|(run, _)| run),
    );

    let draft = self.composed_mut();

    let focused = draft.text.focused;

    let writing = draft.review.writing.take();

    *draft = Draft {
      review: Review {
        writing,
        ..Review::default()
      },
      ..Draft::default()
    };

    draft.text.focused = focused;

    self.settle_review();
  }

  fn submit_commit(&mut self, publish: Publish) {
    let Some(dialog) = self.commit_dialog().filter(|dialog| dialog.ready())
    else {
      return;
    };

    let message = Some(dialog.message.text.clone())
      .filter(|message| !message.trim().is_empty());

    self.send_commit(
      dialog.branch.clone(),
      dialog.chosen(),
      message,
      publish,
      dialog.thread,
    );
  }

  pub(crate) fn submit_project(&mut self) {
    let Some(Dialog::AddProject(form)) = &mut self.dialog else {
      return;
    };

    if !form.phase.editable() {
      return;
    }

    let command = match form.command() {
      Ok(command) => command,
      Err(error) => {
        form.phase = FormPhase::Refused(error);
        return;
      }
    };

    form.phase = FormPhase::Editing;

    if self.run(command.clone()) {
      self.sent(command);
    }
  }

  pub(crate) fn suggestion(&self) -> Option<(RunId, &str)> {
    let thread = self.thread()?;

    let draft = self.composed();

    let writable = !self.offline()
      && self.editing().is_none()
      && self.pending(thread).is_none();

    let empty =
      !draft.has_message() && draft.text.text.is_empty() && !self.fresh();

    self
      .model
      .suggestion(thread)
      .filter(|(run, _)| writable && empty && !self.skipped.contains(run))
  }

  pub(crate) fn surface(&self) -> Option<Surface> {
    let diff = (self.diff.tab == Visibility::Shown).then_some(Surface::Diff);

    let file = self.viewed().map(|_| Surface::File);

    match self.front {
      Surface::Diff => diff.or(file),
      Surface::File => file.or(diff),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn sweep(&mut self, now: i64) {
    let (Some(attachments), Some((path, _)), None) =
      (&self.attachments, &self.drafts_saved, &self.error)
    else {
      return;
    };

    let swept = attachments.sweep(now, || {
      let current = Drafts::of(self);

      let saved = Drafts::load(path, &current)?;

      let runs = self.model.runs().values();

      let drafts = self.drafts.values();

      Ok(
        runs
          .flat_map(|run| &run.attachments)
          .chain(drafts.flat_map(|draft| &draft.attachments))
          .cloned()
          .chain(saved.into_iter().flat_map(Drafts::attachments))
          .collect(),
      )
    });

    if let Err(error) = swept {
      self.error = Some(error.to_string());
    }
  }

  pub(crate) fn switch_blocked(
    &self,
    thread: ThreadId,
  ) -> Option<&'static str> {
    let worktree = &self.model.threads().get(&thread)?.worktree;

    let committing = self.model.threads().values().any(|thread| {
      thread.worktree == *worktree
        && matches!(thread.commit, Some(CommitState::Committing { .. }))
    });

    if committing {
      Some("Git action in progress.")
    } else if self.model.active(thread) || self.model.worktree_busy(thread) {
      Some(
        "A run is queued or running in this worktree. Switch branches when it \
         finishes.",
      )
    } else {
      None
    }
  }

  pub(crate) fn switch_model(&mut self, name: &str, tx: &mut Tx) -> bool {
    let picker = Picker {
      search: TextEdit::new(name),
      ..Picker::default()
    };

    let models = self.models(&picker).shown;

    let exact = models.iter().find(|(_, _, value)| {
      value.name.eq_ignore_ascii_case(name)
        || value.value.eq_ignore_ascii_case(name)
    });

    let chosen = match (exact, models.as_slice()) {
      _ if name.is_empty() => None,
      (Some(model), _) | (None, [model]) => Some(model),
      (None, _) => None,
    }
    .map(|(harness, option, value)| {
      ((*harness).clone(), option.id.clone(), value.value.clone())
    });

    let Some((harness, option, value)) = chosen else {
      self.open_picker(picker, tx);
      return true;
    };

    self.choose_model(harness, option, value)
  }

  pub(crate) fn switchable(&self) -> bool {
    let pane = self
      .thread()
      .is_some_and(|thread| self.sides.values().any(|side| *side == thread));

    self.selection != Selection::Automations
      && self.answering().is_none()
      && self.editing().is_none()
      && !pane
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn sync_menu(&mut self) {
    let Some((handle, shown)) = self.menu.take() else {
      return;
    };

    let bar = MenuBar::of(self);

    if bar != shown
      && let Err(error) = handle.set_menu(bar.items())
    {
      self.error = Some(format!("failed to set the menu bar: {error}"));
      return;
    }

    self.menu = Some((handle, bar));
  }

  pub(crate) fn tab(&self, picker: &Picker) -> HarnessName {
    match &picker.rail {
      Rail::Harness(harness) => harness.clone(),
      Rail::Active | Rail::Favorites => self.active(),
    }
  }

  fn take(&mut self, attachment: Attachment) -> bool {
    let staged = &self.composed().attachments;

    if staged.contains(&attachment) {
      return true;
    }

    let admitted =
      Attachment::admit(staged.iter().chain([&attachment]).map(|attachment| {
        let size = attachment
          .path()
          .metadata()
          .map_or(0, |metadata| metadata.len());

        (attachment, size)
      }));

    match admitted {
      Ok(()) => {
        self.attach([attachment]);
        true
      }
      Err(refusal) => {
        self.error = Some(refusal.to_string());
        false
      }
    }
  }

  pub(crate) fn take_over(&mut self) {
    let Some(Rebind::Conflict {
      action,
      binding,
      holder,
    }) = self.rebind
    else {
      return;
    };

    self.keymap.set(holder, Binding::Unassigned);

    self.bind(action, binding);
  }

  pub(crate) fn terminal_mut(&mut self, id: u32) -> Option<&mut Terminal> {
    self.drawer_mut()?.terminal_mut(id)
  }

  pub(crate) fn theme(&self, tone: Tone) -> &Skin {
    self
      .gallery
      .skin(self.preferences.theme(tone))
      .filter(|skin| skin.look(tone).is_some())
      .unwrap_or(&self.gallery.skins[0])
  }

  pub(crate) fn thread(&self) -> Option<ThreadId> {
    match self.selection {
      Selection::Thread(thread) => Some(thread),
      Selection::Automations
      | Selection::Inbox
      | Selection::None
      | Selection::Project(_) => None,
    }
  }

  pub(crate) fn threads(&self, project: ProjectId) -> Vec<(ThreadId, Status)> {
    let mut roots = self
      .model
      .threads_of(project)
      .filter(|(_, thread)| !thread.archived && !self.nested(thread))
      .map(|(id, _)| (id, Status::of_thread(self, id)))
      .collect::<Vec<(ThreadId, Status)>>();

    roots.sort_by_key(|(thread, _)| {
      let rank = self
        .lineage(*thread)
        .iter()
        .map(|(_, status)| status.rank())
        .min()
        .unwrap_or_default();

      (rank.min(2), Reverse(*thread))
    });

    roots
      .into_iter()
      .flat_map(|(root, _)| self.lineage(root))
      .collect()
  }

  pub(crate) fn tick(&self, now: i64) -> Option<i64> {
    self
      .model
      .runs()
      .iter()
      .filter(|(_, run)| run.state == RunState::Running)
      .filter_map(|(id, _)| self.timings.get(id).map(|timing| timing.started))
      .chain(
        self
          .model
          .pending_approvals()
          .filter_map(|(id, _)| self.asked.get(&id).copied()),
      )
      .chain(
        self
          .thread()
          .and_then(|thread| self.model.jobs(thread))
          .into_iter()
          .flat_map(|(_, jobs)| jobs)
          .filter_map(|job| job.started.map(i64::from)),
      )
      .chain(
        self
          .thread()
          .and_then(|thread| self.model.threads().get(&thread))
          .filter(|thread| thread.worktree_state.pending())
          .and_then(|thread| thread.setup.started())
          .map(i64::from),
      )
      .map(|start| now + 1000 - (now - start).rem_euclid(1000))
      .chain(
        self
          .model
          .threads()
          .keys()
          .filter_map(|thread| self.resets(*thread))
          .filter(|at| *at > now)
          .map(|at| at - (at - now).div_euclid(60_000) * 60_000 + 1),
      )
      .min()
  }

  pub(crate) fn title(&self) -> String {
    let thread = self
      .thread()
      .and_then(|thread| self.model.threads().get(&thread));

    let project = thread
      .map(|thread| thread.project)
      .or_else(|| self.hero())
      .and_then(|project| self.model.projects().get(&project));

    match (self.selection, project, thread) {
      (Selection::Automations, ..) => "Scheduled".into(),
      (Selection::Inbox, ..) => "Inbox".into(),
      (_, Some(project), Some(thread)) => {
        format!("{} / {}", project.name, thread.title)
      }
      (_, Some(project), None) => project.name.clone(),
      _ => Self::NAME.into(),
    }
  }

  fn titled(&self, palette: &CommandPalette, thread: &Thread) -> bool {
    palette.matches(&thread.title)
      || palette.matches(&self.model.projects()[&thread.project].name)
  }

  pub(crate) fn toggle(&mut self, key: &str) {
    if !self.expanded.remove(key) {
      self.expanded.insert(key.to_owned());
    }
  }

  pub(crate) fn toggle_details(&mut self) {
    self.preferences.details = self.preferences.details.toggle();

    self.revisit();
  }

  pub(crate) fn toggle_enabled(&mut self, harness: &HarnessName) {
    let Some(info) = self.harnesses.iter().find(|info| info.name == *harness)
    else {
      return;
    };

    let enabled = !info.enabled;

    let default = self
      .builtins
      .iter()
      .find(|builtin| {
        Some(&builtin.name) == info.base.as_ref().or(Some(harness))
      })
      .is_none_or(|builtin| builtin.enabled);

    self.configure_settings(vec![mikage_protocol::Change {
      key: SettingKey::Enabled {
        harness: harness.clone(),
      },
      scope: mikage_protocol::Scope::Global,
      value: (enabled != default).then_some(SettingValue::Bool(enabled)),
    }]);
  }

  pub(crate) fn toggle_favorite(
    &mut self,
    harness: HarnessName,
    model: String,
  ) {
    self.toggle_listed(SettingKey::Favorites { harness }, model);
  }

  pub(crate) fn toggle_hidden(&mut self, harness: HarnessName, model: String) {
    self.toggle_listed(SettingKey::Hidden { harness }, model);
  }

  fn toggle_listed(&mut self, key: SettingKey, model: String) {
    let mut list = self.model.settings().list(&key).to_vec();

    if let Some(index) = list.iter().position(|listed| *listed == model) {
      list.remove(index);
    } else {
      list.push(model);
    }

    self.configure_settings(vec![mikage_protocol::Change {
      key,
      scope: mikage_protocol::Scope::Global,
      value: (!list.is_empty()).then(|| list.into()),
    }]);
  }

  pub(crate) fn toggle_mcp_server(&mut self, server: &McpName) {
    let enabled = self
      .model
      .settings()
      .mcp_servers()
      .iter()
      .any(|info| info.name == *server && info.enabled);

    self.configure_settings(vec![mikage_protocol::Change {
      key: SettingKey::McpEnabled {
        server: server.clone(),
      },
      scope: mikage_protocol::Scope::Global,
      value: enabled.then_some(SettingValue::Bool(false)),
    }]);
  }

  pub(crate) fn toggle_picker(&mut self, tx: &mut Tx) {
    if self.picker().is_some() {
      self.popover = None;
      tx.focus(self.field(), false);
      return;
    }

    self.open_picker(Picker::default(), tx);
  }

  pub(crate) fn toggle_sidebar(&mut self) {
    match &mut self.frame {
      Frame::Narrow { sheet } => *sheet = sheet.toggle(),
      Frame::Wide { .. } => {
        self.preferences.sidebar = self.preferences.sidebar.toggle();
      }
    }
  }

  pub(crate) fn toggle_terminal(&mut self) -> Option<u32> {
    let thread = self.thread()?;

    let drawer = self.drawers.entry(thread).or_default();

    match drawer.visibility {
      Visibility::Hidden if drawer.groups.is_empty() => {
        self.open_terminal(None)
      }
      Visibility::Hidden => {
        drawer.visibility = Visibility::Shown;
        Some(drawer.active)
      }
      Visibility::Shown => {
        drawer.visibility = Visibility::Hidden;
        None
      }
    }
  }

  pub(crate) fn toggle_wrap(&mut self) {
    self.preferences.wrap = !self.preferences.wrap;

    self.diff.configure(&self.preferences);

    self.file.configure(&self.preferences);
  }

  fn tool(&self, run: RunId, index: usize) -> Option<&[ToolContent]> {
    let data = self.model.runs().get(&run).filter(|run| !run.rewound)?;

    match self
      .streams
      .get(&run)
      .unwrap_or(&data.transcript)
      .items()
      .get(index)?
    {
      Item::ToolCall { detail, .. } => Some(&detail.content),
      Item::Compaction { .. }
      | Item::Message { .. }
      | Item::Plan { .. }
      | Item::Retry(_)
      | Item::Thought { .. } => None,
    }
  }

  pub(crate) fn travel(&mut self, forward: bool) -> bool {
    let Some(selection) = self.history.step(forward) else {
      return false;
    };

    self.show(selection);

    true
  }

  pub(crate) fn triage(&mut self, bulk: Bulk, threads: &[ThreadId]) {
    if bulk != Bulk::Delete {
      self.bulk(bulk, threads, None);
      return;
    }

    let targets = bulk.targets(self, threads, None);

    if !targets.is_empty() {
      self.dialog = Some(Dialog::Confirm(Confirm::DeleteThreads(targets)));
    }
  }

  pub(crate) fn turn_of(&self, url: &str) -> Option<(RunId, String)> {
    let thread = self.thread()?;

    let path = Utf8Path::new(Location::parse(url)?.path);

    let path = path
      .strip_prefix(&self.model.threads().get(&thread)?.worktree)
      .unwrap_or(path)
      .as_str();

    let suffix = format!("/{path}");

    for run in self.turns(thread).iter().rev() {
      let matches = self.model.runs()[run]
        .changes
        .iter()
        .filter(|change| {
          change.path == path
            || (!path.contains('/') && change.path.ends_with(&suffix))
        })
        .collect::<Vec<&FileChange>>();

      match matches.as_slice() {
        [] => {}
        [change] => return Some((*run, change.path.clone())),
        _ => return None,
      }
    }

    None
  }

  pub(crate) fn turns(&self, thread: ThreadId) -> Vec<RunId> {
    self
      .model
      .runs_of(thread)
      .filter(|(_, run)| !run.rewound && run.end.is_some())
      .map(|(id, _)| id)
      .collect()
  }

  pub(crate) fn undo(&mut self, now: i64) -> bool {
    if self.undoing(now).is_none() {
      return false;
    }

    self
      .undo
      .take()
      .into_iter()
      .flat_map(|(undo, _)| undo.commands())
      .all(|command| self.run(command))
  }

  pub(crate) fn undoing(&self, now: i64) -> Option<&Undo> {
    self
      .undo
      .as_ref()
      .filter(|(_, at)| now - at < Undo::DURATION)
      .map(|(undo, _)| undo)
  }

  fn unopened(error: impl Display) -> String {
    format!("Could not open the link: {error}")
  }

  pub(crate) fn unready(&self, harness: &HarnessName) -> Option<&Probe> {
    self
      .model
      .harnesses()
      .get(harness)
      .filter(|probe| match probe.status {
        ProbeStatus::Ready => false,
        ProbeStatus::Checking => probe.options.is_empty(),
        ProbeStatus::Disabled
        | ProbeStatus::Error
        | ProbeStatus::Missing
        | ProbeStatus::Unauthenticated
        | ProbeStatus::Warning => true,
      })
  }

  pub(crate) fn unsaved(&self) -> Vec<mikage_protocol::Change> {
    if self.thread().is_some() {
      return Vec::new();
    }

    let settings = self.model.settings();

    let harness = self.active();

    let saved = settings.config(None, &harness);

    (settings.harness(None) != harness)
      .then(|| (SettingKey::Harness, harness.to_string()))
      .into_iter()
      .chain(
        self
          .choices()
          .config(&harness)
          .into_iter()
          .filter(|(option, value)| saved.get(option) != Some(value))
          .map(|(option, value)| {
            (
              SettingKey::Option {
                harness: harness.clone(),
                option,
              },
              value,
            )
          }),
      )
      .map(|(key, value)| mikage_protocol::Change {
        key,
        scope: None.into(),
        value: Some(value.into()),
      })
      .collect()
  }

  fn unsent(&mut self, key: DraftKey, prompt: Prompt, error: &str) {
    self.error = Some(Self::unsent_notice(error));

    let prompt = match (key, AutomationDraft::request(&prompt.text)) {
      (DraftKey::Automation, Some(request)) => Prompt {
        text: request.into(),
        ..prompt
      },
      _ => prompt,
    };

    self.give_back(key, Draft::from(prompt));
  }

  fn unsent_notice(error: impl Display) -> String {
    format!("Message not sent: {error}")
  }

  pub(crate) fn update(&self) -> Option<Version> {
    self
      .preferences
      .latest_release
      .filter(|latest| *latest > self.version)
  }

  fn update_queued(&mut self, run: RunId, text: &str) {
    let text = match text.parse::<PromptText>() {
      Ok(text) => text,
      Err(error) => {
        self.error = Some(Self::unsent_notice(&error));
        return;
      }
    };

    let updated = self.run(Command::EditRun {
      attachments: self.composed().attachments.clone(),
      run,
      text,
    });

    if updated {
      self.cancel_edit();
    }
  }

  pub(crate) fn usage_mut(&mut self) -> Option<&mut UsageView> {
    match &mut self.modal {
      Some(Modal::Usage(view)) => Some(view),
      Some(Modal::Settings(_) | Modal::Viewer(_)) | None => None,
    }
  }

  fn view(&mut self) {
    if self.window == WindowFocus::Blurred || self.connection.remote().is_none()
    {
      return;
    }

    for thread in [self.thread(), self.side_chat()].into_iter().flatten() {
      if let Some(run) = self.model.unread(thread)
        && self.viewing.insert(run)
      {
        self.run(Command::ViewThread { run, thread });
      }
    }
  }

  pub(crate) fn viewed(&self) -> Option<&FilePanel> {
    Some(&self.file)
      .filter(|file| file.thread.is_some() && file.thread == self.thread())
  }

  pub(crate) fn visible(&self) -> Vec<ThreadId> {
    let shelved = |shown: Visibility, shelf: Shelf| {
      (shown == Visibility::Shown)
        .then(|| self.recent(shelf))
        .into_iter()
        .flatten()
        .map(|(thread, _)| thread)
    };

    self
      .row_threads()
      .into_iter()
      .chain(shelved(self.snoozed, Shelf::Snoozed))
      .chain(shelved(self.settled, Shelf::Settled))
      .collect()
  }

  pub(crate) fn waiting(&self) -> Vec<ThreadId> {
    self
      .model
      .threads()
      .iter()
      .rev()
      .filter(|(_, thread)| {
        Shelf::of(thread).is_some_and(|shelf| shelf != Shelf::Snoozed)
      })
      .map(|(id, _)| *id)
      .filter(|thread| self.pending(*thread).is_some())
      .collect()
  }

  pub(crate) fn within<T>(
    &mut self,
    thread: ThreadId,
    act: impl FnOnce(&mut Self) -> T,
  ) -> T {
    if self.side_chat() != Some(thread) {
      return act(self);
    }

    let selection =
      mem::replace(&mut self.selection, Selection::Thread(thread));

    let result = act(self);

    self.selection = selection;

    self.settle_review();

    result
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn write_drafts(&mut self, drafts: Drafts) {
    let Some((path, _)) = self.drafts_saved.take() else {
      return;
    };

    if let Err(error) = drafts.save(&path) {
      self.error = Some(error.to_string());
    }

    self.drafts_saved = Some((path, drafts));

    self.drafts_unsaved = None;
  }
}

fn matching<'a>(files: &'a [String], query: &str) -> Vec<&'a str> {
  const LIMIT: usize = 50;

  let fold = rune_kit::search::Fold::default();

  let found =
    |text: &str| query.is_empty() || !fold.find(text, query).is_empty();

  let mut matches = files
    .iter()
    .map(String::as_str)
    .filter(|path| found(path))
    .collect::<Vec<&str>>();

  matches.sort_by_cached_key(|path| {
    let name = path.rsplit('/').next().unwrap_or(path);
    (
      fold
        .find(name, query)
        .first()
        .is_none_or(|range| range.start != 0),
      !found(name),
    )
  });

  matches.truncate(LIMIT);

  matches
}

#[cfg(test)]
pub(crate) mod tests {
  use {
    super::{review_comment::tests::comment, *},
    indoc::{formatdoc, indoc},
    mikage_protocol::{AgentEvent, Item, Record, Tail, Timestamp, Update},
    rune::{ClipboardContent, FileDialogError, FileDialogs},
    std::assert_matches,
    tempfile::TempDir,
  };

  struct Foo;

  impl Remote for Foo {
    fn address(&self) -> String {
      "foo".into()
    }

    fn request(&self, _: Request, _: Outbox) {}
  }

  impl State {
    pub(crate) fn deliver(&mut self, event: Event) {
      self.receive(
        Message::Notification(Notification::Event(Record {
          at: None,
          event,
          sequence: 1,
        })),
        0,
      );
    }
  }

  pub(crate) fn turned(
    state: &mut State,
    turns: &[&[&str]],
  ) -> (ThreadId, Vec<RunId>) {
    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let session = SessionId::generate();

    let runs = turns
      .iter()
      .map(|_| RunId::generate())
      .collect::<Vec<RunId>>();

    let events = [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/foo/bar".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: session,
        native: None,
        since: None,
        thread,
      },
    ]
    .into_iter()
    .chain(runs.iter().zip(turns).flat_map(|(run, files)| {
      [
        Event::RunQueued {
          attachments: Vec::new(),
          fresh: false,
          id: *run,
          origin: Origin::User,
          prompt: "foo".into(),
          steer: false,
          thread,
        },
        Event::RunCheckpointed {
          checkpoint: "foo".into(),
          id: *run,
        },
        Event::RunStarted {
          id: *run,
          prompt: "foo".into(),
          session,
        },
        Event::ItemUpdated {
          index: 0,
          item: Item::ToolCall {
            detail: ToolDetail {
              content: vec![ToolContent::Diff {
                new: "foo".into(),
                old: None,
                path: "/foo/bar/baz".into(),
              }],
              kind: ToolKind::Edit,
              ..ToolDetail::default()
            },
            id: "foo".into(),
            status: ToolCallStatus::Completed,
            title: "bar".into(),
          },
          run: *run,
        },
        Event::RunDiffed {
          checkpoint: "bar".into(),
          files: files
            .iter()
            .map(|path| FileChange {
              additions: 1,
              deletions: 0,
              path: (*path).into(),
            })
            .collect(),
          id: *run,
        },
        Event::RunCompleted {
          id: *run,
          stop_reason: StopReason::EndTurn,
          transcript: Transcript::default(),
        },
      ]
    }))
    .collect::<Vec<Event>>();

    for event in events {
      state.model.apply(&event).unwrap();
    }

    state.selection = Selection::Thread(thread);

    (thread, runs)
  }

  #[test]
  fn cursor() {
    let mut state = State::new();

    scene::demo(&mut state);

    state.select(Selection::Inbox);

    let older = state.attended().unwrap();

    let (approval, _) = state.pending(older).unwrap();

    let (newer, session) = state
      .model
      .sessions()
      .iter()
      .filter(|(_, session)| session.thread > older)
      .filter(|(id, _)| state.model.session_run(**id).is_some())
      .map(|(id, session)| (session.thread, *id))
      .next_back()
      .unwrap();

    let mut receive = |event| {
      state.deliver(event);

      state.attended()
    };

    assert_eq!(
      receive(Event::ApprovalRequested {
        detail: ToolDetail::default(),
        id: ApprovalId::generate(),
        input: false,
        options: Vec::new(),
        session,
        title: "foo".into(),
      }),
      Some(older),
    );

    assert_eq!(
      receive(Event::ApprovalExpired {
        id: approval,
        reason: "foo".into(),
      }),
      Some(newer),
    );
  }

  #[test]
  fn diff_source() {
    let mut state = State::new();

    let (thread, runs) = turned(&mut state, &[&["foo"], &["bar"]]);

    let recording = Recording::new(&mut state);

    state.diff.expanded.insert("bar".into());

    let turn = |run| {
      Request::Command(Command::Diff {
        options: DiffOptions {
          base: None,
          ignore_whitespace: true,
          scope: DiffScope::Turn { run },
        },
        thread,
      })
    };

    state.open_diff(Scope::Latest, None);

    assert_eq!(state.preferences.inspector, Visibility::Shown);

    assert!(state.diff.loading(thread));

    state.open_diff(
      Scope::Turn {
        run: RunId::generate(),
      },
      None,
    );

    assert_eq!(state.diff_scope(thread), Scope::Latest);

    state.open_diff(Scope::Turn { run: runs[0] }, Some("foo".into()));

    assert_eq!(state.diff.expanded, ["foo".to_owned()].into());

    state.open_diff(
      Scope::Tool {
        index: 0,
        run: runs[0],
      },
      None,
    );

    assert_eq!(
      state
        .diff
        .state
        .files()
        .iter()
        .map(rune_kit::diff::FileDiff::path)
        .collect::<Vec<&str>>(),
      ["baz"],
    );

    assert!(!state.diff.collapsed());

    state.open_diff(
      Scope::Tool {
        index: 1,
        run: runs[0],
      },
      None,
    );

    assert_eq!(state.diff_scope(thread), Scope::Changes);

    state.open_diff(Scope::Latest, None);

    let run = RunId::generate();

    for event in [
      Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: run,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread,
      },
      Event::RunCheckpointed {
        checkpoint: "foo".into(),
        id: run,
      },
      Event::RunStarted {
        id: run,
        prompt: "foo".into(),
        session: state.model.runs()[&runs[0]].session.unwrap(),
      },
    ] {
      state.model.apply(&event).unwrap();
    }

    state.deliver(Event::RunDiffed {
      checkpoint: "bar".into(),
      files: Vec::new(),
      id: run,
    });

    state
      .model
      .apply(&Event::RunCompleted {
        id: run,
        stop_reason: StopReason::EndTurn,
        transcript: Transcript::default(),
      })
      .unwrap();

    state.deliver(Event::ThreadRewound {
      run: runs[1],
      thread,
    });

    state.preferences.pick(thread, Scope::Changes);

    state.preferences.inspector = Visibility::Hidden;

    state.deliver(Event::ThreadRewound {
      run: runs[0],
      thread,
    });

    let view = |run| Request::Command(Command::ViewThread { run, thread });

    recording.requests([
      turn(runs[1]),
      turn(runs[1]),
      turn(runs[0]),
      Request::Command(Command::Diff {
        options: DiffOptions {
          base: None,
          ignore_whitespace: true,
          scope: DiffScope::Changes,
        },
        thread,
      }),
      turn(runs[1]),
      view(runs[1]),
      turn(run),
      view(run),
      turn(runs[0]),
    ]);

    state.preferences.pick(thread, Scope::Latest);

    assert_eq!(state.source(thread), Source::NoTurns);
  }

  #[test]
  fn turn_of() {
    #[track_caller]
    fn case(state: &State, url: &str, expected: Option<(RunId, &str)>) {
      assert_eq!(
        state.turn_of(url),
        expected.map(|(run, path)| (run, path.to_owned())),
      );
    }

    let mut state = State::new();

    let (_, runs) = turned(
      &mut state,
      &[
        &["foo/bar.rs", "baz.rs"],
        &["qux/bar.rs"],
        &["foo/baz.rs", "qux/baz.rs"],
      ],
    );

    case(&state, "/foo/bar/foo/bar.rs", Some((runs[0], "foo/bar.rs")));

    case(&state, "qux/bar.rs:3", Some((runs[1], "qux/bar.rs")));

    case(&state, "bar.rs", Some((runs[1], "qux/bar.rs")));

    case(&state, "baz.rs", None);

    case(&state, "/foo/bar.rs", None);

    case(&state, "https://foo", None);
  }

  #[test]
  fn completions() {
    let mut state = State::new();

    scene::slash(&mut state);

    state.preferences.details = Visibility::Hidden;

    let names = |state: &State| {
      state.completions().map(|completions| {
        completions
          .into_iter()
          .map(|completion| completion.name().to_owned())
          .collect::<Vec<String>>()
      })
    };

    assert_eq!(
      names(&state),
      Some(vec!["review".into(), "release-notes".into()]),
    );

    state.composed_mut().text = TextEdit::new("/zzz");

    assert_eq!(names(&state), Some(Vec::new()));

    state.composed_mut().text = TextEdit::new("/review foo");

    assert_eq!(names(&state), None);

    state.composed_mut().text = TextEdit::new("review");

    assert_eq!(names(&state), None);

    state.composed_mut().text = TextEdit::new("/");

    state.dismissed = Some("/".into());

    assert_eq!(names(&state), None);

    state.composed_mut().text = TextEdit::new("/re");

    assert!(state.complete(1, &mut Tx::default()));

    assert_eq!(state.composed().text.text, "/release-notes ");

    state.files.insert(
      state.scope().unwrap(),
      Listing::Ready(vec![
        "bar/foo.rs".into(),
        "foo/bar.rs".into(),
        "baz".into(),
      ]),
    );

    state.composed_mut().text = TextEdit::new("see @");

    assert_eq!(
      names(&state),
      Some(vec!["bar/foo.rs".into(), "foo/bar.rs".into(), "baz".into()]),
    );

    state.composed_mut().text = TextEdit::new("see @ba");

    assert_eq!(
      names(&state),
      Some(vec!["foo/bar.rs".into(), "baz".into(), "bar/foo.rs".into()]),
    );

    state.composed_mut().text = TextEdit::new("see @ba ");

    assert_eq!(names(&state), None);

    state.composed_mut().text = TextEdit::new("see @ba");

    assert!(state.complete(2, &mut Tx::default()));

    assert_eq!(state.composed().text.text, "see @bar/foo.rs ");

    assert!(!state.complete(0, &mut Tx::default()));

    let session = state
      .model
      .live_sessions(state.thread().unwrap())
      .next()
      .unwrap()
      .0;

    state
      .model
      .apply(&Event::SessionCommands {
        commands: ["clear", "fork", "model"]
          .into_iter()
          .map(|name| SlashCommand {
            description: "foo".into(),
            hint: None,
            name: name.into(),
          })
          .collect(),
        id: session,
      })
      .unwrap();

    state.composed_mut().text = TextEdit::new("/");

    state.dismissed = None;

    assert_eq!(
      names(&state),
      Some(vec![
        "model".into(),
        "side".into(),
        "btw".into(),
        "fork".into(),
        "clear".into(),
        "model".into(),
      ]),
    );

    state.composed_mut().text = TextEdit::new("/cl");

    assert_eq!(
      state.completions(),
      Some(vec![Completion::Builtin(Builtin::Clear)]),
    );

    assert!(state.complete(0, &mut Tx::default()));

    assert!(state.fresh());

    assert_eq!(state.composed().text.text, "");

    let recording = Recording::new(&mut state);

    state.poll(0.0, &mut Tx::default());

    state.composed_mut().text = TextEdit::new("@");

    state.poll(0.0, &mut Tx::default());

    let (project, thread) = state.scope().unwrap();

    recording.requests([Request::Command(Command::Files { project, thread })]);
  }

  #[test]
  fn alerts() {
    #[track_caller]
    fn case(mode: NotificationMode, focused: bool, posts: bool, sounds: bool) {
      let mut state = State::new();

      let (project, thread, run) = (
        ProjectId::generate(),
        ThreadId::generate(),
        RunId::generate(),
      );

      for event in [
        Event::ProjectCreated {
          id: project,
          name: "foo".into(),
          root: "/foo".into(),
        },
        Event::ThreadCreated {
          id: thread,
          parent: None,
          pending: false,
          project,
          title: "bar".into(),
          worktree: "/foo/bar".into(),
        },
        Event::RunQueued {
          attachments: Vec::new(),
          fresh: false,
          id: run,
          origin: Origin::User,
          prompt: "foo".into(),
          steer: false,
          thread,
        },
      ] {
        state.model.apply(&event).unwrap();
      }

      state.receive(Message::Connected(Arc::new(Foo)), 0);

      state.preferences.notifications = mode;

      state.focus(focused);

      state.deliver(Event::RunFailed {
        id: run,
        message: "baz".into(),
        transcript: Transcript::default(),
      });

      let alert = Alert {
        body: "Failed: baz".into(),
        sound: Sound::Input,
        thread,
        title: "bar".into(),
      };

      assert_eq!(
        (state.alerts, state.chimes),
        (
          posts.then_some(alert).into_iter().collect(),
          sounds.then_some(Sound::Input).into_iter().collect(),
        ),
      );
    }

    case(NotificationMode::Off, false, false, false);
    case(NotificationMode::Notifications, false, true, false);
    case(NotificationMode::Notifications, true, false, false);
    case(NotificationMode::Sound, true, false, true);
    case(NotificationMode::NotificationsAndSound, false, true, true);

    let mut state = State::new();

    state.consent = Consent::Asked(NotificationMode::Notifications);

    let message = |permission| Message::Permission {
      mode: NotificationMode::Notifications,
      permission,
    };

    state.receive(message(rune_notify::Permission::Denied), 0);

    assert_eq!(
      (state.preferences.notifications, state.consent),
      (
        NotificationMode::Off,
        Consent::Refused(rune_notify::Permission::Denied),
      ),
    );

    state.notify_by(NotificationMode::Sound);

    assert_eq!(
      (state.preferences.notifications, state.consent),
      (NotificationMode::Sound, Consent::Unasked),
    );

    state.receive(message(rune_notify::Permission::Allowed), 0);

    assert_eq!(
      (state.preferences.notifications, state.consent),
      (NotificationMode::Sound, Consent::Unasked),
    );
  }

  #[test]
  fn automation() {
    let mut state = State::new();

    scene::demo(&mut state);

    let recording = Recording::new(&mut state);

    let automation = AutomationId::generate();

    let spec = AutomationSpec {
      config: BTreeMap::new(),
      harness: "foo".parse().unwrap(),
      project: state.project().unwrap(),
      prompt: "bar".into(),
      schedule: Schedule::Interval {
        minutes: NonZeroU32::MIN,
      },
      title: "baz".into(),
    };

    state.run(Command::PauseAutomation {
      automation,
      paused: true,
    });

    let main = state.thread().unwrap();

    let linked = AutomationId::generate();

    for (id, thread) in [(automation, None), (linked, Some(main))] {
      state
        .model
        .apply(&Event::AutomationCreated {
          id,
          next: None,
          spec: spec.clone(),
          thread,
        })
        .unwrap();
    }

    state.select(Selection::Automations);

    state.submit(false, &mut Tx::default());

    state.choose_model("foo".parse().unwrap(), "model".into(), "bar".into());

    state.choose_model("foo".parse().unwrap(), "mode".into(), "baz".into());

    state.composed_mut().text = TextEdit::new(" foo ");

    state.submit(false, &mut Tx::default());

    assert_eq!(state.composed().text.text, "");

    assert_eq!(state.choices, Choices::default());

    state.automation_project(None);

    assert_eq!(state.project(), None);

    let scratch = ProjectId::generate();

    state
      .model
      .apply(&Event::ScratchCreated {
        id: scratch,
        root: "/foo".into(),
      })
      .unwrap();

    assert_eq!(state.project(), Some(scratch));

    state.automation_project(Some(spec.project));

    assert_eq!(state.project(), Some(spec.project));

    state.open_automation(linked);

    assert_eq!(state.selection, Selection::Thread(main));

    state.open_automation(automation);

    assert_eq!(state.selection, Selection::Thread(main));

    recording.requests([
      Request::Command(Command::PauseAutomation {
        automation,
        paused: true,
      }),
      Request::Create(NewThread {
        config: [
          ("mode".into(), "baz".into()),
          ("model".into(), "bar".into()),
        ]
        .into(),
        draft: DraftKey::Automation,
        harness: "foo".parse().unwrap(),
        placement: Placement::Worktree { base: None },
        project: spec.project,
        prompt: Prompt {
          attachments: Vec::new(),
          fresh: false,
          text: "foo\n\nSet this up as an automation with your \
                   create_automation tool: pick the schedule (cron in the \
                   server's local time, an interval or once), a short title, \
                   and a prompt that does the work on its own each run. Runs \
                   post in this thread, where I change the automation by \
                   talking to you. Pass harness: \"foo\" and options: \
                   {\"mode\": \"baz\", \"model\": \"bar\"} \
                   so each run uses the harness, model and permissions I \
                   picked. Then confirm the title and schedule back to me in \
                   a sentence or two. Don't do the work now unless I ask for \
                   a dry run."
            .into(),
        },
      }),
      Request::Scratch { select: false },
      Request::Command(Command::OpenAutomation { automation }),
    ]);
  }

  #[test]
  fn boot() {
    #[track_caller]
    fn case(message: Message, expected: Option<Boot>) {
      let mut state = State::new();

      state.connection = Connection::Booting(Boot::Connecting);

      state.receive(message, 0);

      let boot = match state.connection {
        Connection::Booting(boot) => Some(boot),
        _ => None,
      };

      assert_eq!(boot, expected);
    }

    case(Message::Starting, Some(Boot::Starting));
    case(
      Message::Notification(Notification::Event(Record {
        at: None,
        event: Event::ScratchCreated {
          id: ProjectId::generate(),
          root: "/foo".into(),
        },
        sequence: 1,
      })),
      Some(Boot::Connecting),
    );
    case(Message::Connected(Arc::new(Foo)), None);
    case(Message::Disconnected, None);
    case(Message::Failed("foo".into()), None);
    case(Message::Mismatch(Skew::Newer), None);
  }

  #[test]
  fn branches() {
    let mut state = State::new();

    scene::demo(&mut state);

    state.preferences.details = Visibility::Hidden;

    let recording = Recording::new(&mut state);

    let project = state.project().unwrap();

    state.poll(0.0, &mut Tx::default());

    recording.requests([]);

    state.preferences.inspector = Visibility::Shown;

    state.poll(0.0, &mut Tx::default());

    recording.requests([Request::Command(Command::Branches {
      project,
      thread: None,
    })]);
  }

  #[test]
  fn compare() {
    let mut state = State::new();

    scene::demo(&mut state);

    let recording = Recording::new(&mut state);

    let thread = state.thread().unwrap();

    let options = DiffOptions {
      base: Some("foo".into()),
      ignore_whitespace: false,
      scope: DiffScope::Changes,
    };

    state.compare(DiffOptions {
      scope: DiffScope::Uncommitted,
      ..options.clone()
    });

    assert_eq!(state.diff.options, options);

    recording.requests([Request::Command(Command::Diff { options, thread })]);
  }

  #[test]
  fn copied() {
    let mut state = State::new();

    assert!(!state.copied("foo", 0));

    state.copied = Some(("foo".into(), 1_000));

    assert!(state.copied("foo", 1_999));

    assert!(!state.copied("foo", 2_000));

    assert!(!state.copied("bar", 1_000));
  }

  #[test]
  fn attach() {
    let dir = tempfile::tempdir().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let mut state = State::new();

    state.attachments = Some(Attachments::open(data).unwrap());

    let file = |name: &str, contents: &[u8]| {
      let path = data.join(name);

      std::fs::write(&path, contents).unwrap();

      path.as_str().parse::<Attachment>().unwrap()
    };

    let foo = file("foo", b"foo");

    let bar = file("bar", b"bar");

    let empty = file("baz", b"");

    let image = file(
      "qux.png",
      &encode_png_rgba8(2001, 1, &[0; 2001 * 4]).unwrap(),
    );

    let paths = |attachments: &[&Attachment]| {
      attachments
        .iter()
        .map(|attachment| attachment.path().into())
        .chain(["bar".into()])
        .collect::<Vec<PathBuf>>()
    };

    state.attached(Ok(Some(paths(&[&foo, &bar, &foo]))));

    state.attached(Ok(None));

    assert_eq!(state.composed().attachments, [foo.clone(), bar.clone()]);

    assert_eq!(state.error, None);

    state.detach(&foo);

    assert_eq!(state.composed().attachments, [bar]);

    state.attached(Ok(Some(paths(&[&image, &empty, &image]))));

    assert_eq!(
      state.error.as_deref(),
      Some("'baz' is empty or could not be read."),
    );

    let [_, shrunk] = &state.composed().attachments[..] else {
      panic!("expected two attachments");
    };

    assert_eq!(
      (
        shrunk.name(),
        shrunk.path().starts_with(data.join("attachments")),
        probe_raster_with_format(
          &std::fs::read(shrunk.path()).unwrap(),
          ImageLimits::new(),
        )
        .unwrap()
        .0
        .encoded_size,
      ),
      ("qux.png", true, [2000, 1]),
    );

    state.attached(Err(FileDialogError("foo".into())));

    assert_eq!(state.error.as_deref(), Some("foo"));
  }

  #[test]
  fn paste() {
    #[track_caller]
    fn case(
      scene: fn(&mut State),
      focused: bool,
      modifiers: Mods,
      content: &ClipboardContent,
      text: &str,
      attached: &[(&str, &[u8])],
    ) {
      let dir = tempfile::tempdir().unwrap();

      let data = Utf8Path::from_path(dir.path()).unwrap();

      let clipboard = rune::clipboard::memory();

      clipboard.set_content(content.clone());

      let mut app = TestApp::scene(|s| {
        scene(s);
        s.attachments = Some(Attachments::open(data).unwrap());
      });

      app.runtime.use_clipboard(&clipboard);

      if focused {
        app.press("composer");
      }

      for _ in 0..2 {
        app.types(Key::Command('v'), modifiers).frame();
      }

      let draft = app.state().composed();

      assert_eq!(draft.text.text, text);

      assert_eq!(
        draft
          .attachments
          .iter()
          .map(|attachment| {
            (
              attachment.name().to_owned(),
              std::fs::read(attachment.path()).unwrap(),
            )
          })
          .collect::<Vec<(String, Vec<u8>)>>(),
        attached
          .iter()
          .map(|(name, contents)| ((*name).into(), contents.to_vec()))
          .collect::<Vec<(String, Vec<u8>)>>(),
      );
    }

    let command = Mods {
      cmd: true,
      ..Mods::default()
    };

    let inline = Mods {
      shift: true,
      ..command
    };

    let large = "a".repeat(PastedText::LARGE);

    let small = &large[1..];

    let image = ClipboardImage::from_rgba(1, 1, &[0; 4]).unwrap();

    let picture = ClipboardContent::new("").with_image(image.clone());

    let wide = ClipboardImage::from_rgba(2001, 1, &[0; 2001 * 4]).unwrap();

    let shrunk =
      Shrunk::new(Pasted::IMAGE, wide.png(), Attachment::IMAGE).unwrap();

    let wide = ClipboardContent::new("").with_image(wide);

    let copied = tempfile::NamedTempFile::new().unwrap();

    std::fs::write(copied.path(), "foo").unwrap();

    let name = copied.path().file_name().unwrap().to_str().unwrap();

    let files = ClipboardContent::new(name).with_files([copied.path().into()]);

    for focused in [false, true] {
      case(
        scene::demo,
        focused,
        command,
        &small.into(),
        &small.repeat(2),
        &[],
      );

      case(
        scene::demo,
        focused,
        command,
        &large.as_str().into(),
        "",
        &[("pasted-text.txt", large.as_bytes()); 2],
      );

      case(
        scene::demo,
        focused,
        inline,
        &large.as_str().into(),
        &large.repeat(2),
        &[],
      );

      case(
        scene::demo,
        focused,
        command,
        &picture,
        "",
        &[("pasted-image.png", image.png()); 2],
      );

      case(
        scene::demo,
        focused,
        command,
        &wide,
        "",
        &[("pasted-image.png", shrunk.contents.as_slice()); 2],
      );

      case(scene::demo, focused, command, &files, "", &[(name, b"foo")]);

      case(scene::question_input, focused, command, &picture, "", &[]);
    }
  }

  #[test]
  fn paste_editing() {
    let dir = tempfile::tempdir().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let mut state = State::new();

    scene::question_input(&mut state);

    let run = RunId::generate();

    state
      .model
      .apply(&Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: run,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread: state.thread().unwrap(),
      })
      .unwrap();

    let recording = Recording::new(&mut state);

    state.attachments = Some(Attachments::open(data).unwrap());

    state.edit_queued(run);

    state.composed_mut().text = TextEdit::default();

    state.submit(false, &mut Tx::default());

    let image = ClipboardImage::from_rgba(1, 1, &[0; 4]).unwrap();

    assert!(state.paste_file(&ClipboardContent::new("").with_image(image)));

    let attachments = state.composed().attachments.clone();

    state.submit(false, &mut Tx::default());

    recording.requests([Request::Command(Command::EditRun {
      attachments,
      run,
      text: "".parse().unwrap(),
    })]);
  }

  #[test]
  fn paste_unwritable() {
    let dir = tempfile::tempdir().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let path = data.join("attachments");

    let mut state = State::new();

    state.attachments = Some(Attachments::open(data).unwrap());

    std::fs::remove_dir(&path).unwrap();

    std::fs::write(&path, "foo").unwrap();

    let image = ClipboardImage::from_rgba(1, 1, &[0; 4]).unwrap();

    assert!(state.paste_file(&ClipboardContent::new("").with_image(image)));

    assert_eq!(
      state.error,
      Some(format!("failed to write pasted file to `{path}`")),
    );

    assert_eq!(state.composed().attachments, []);
  }

  #[test]
  fn native_file_dialogs() {
    FileDialogs::native();
  }

  #[test]
  fn drafts() {
    let mut state = State::new();

    scene::demo(&mut state);

    let main = state.thread().unwrap();

    let other = state
      .numbered(0)
      .into_iter()
      .chain(state.numbered(1))
      .find(|thread| *thread != main)
      .unwrap();

    state.composed_mut().text = TextEdit::new("foo");

    let attachment = "/foo".parse::<Attachment>().unwrap();

    state.attach([attachment.clone()]);

    state.select(Selection::Thread(other));

    assert_eq!(state.composed().text.text, "");

    assert_eq!(state.composed().attachments, []);

    state.composed_mut().text = TextEdit::new("bar");

    state.select(Selection::Thread(main));

    assert_eq!(state.composed().text.text, "foo");

    assert_eq!(state.composed().attachments, [attachment]);

    state.composed_mut().attachments.clear();

    state.composed_mut().text = TextEdit::new(" ");

    state.select(Selection::Thread(other));

    assert_eq!(state.composed().text.text, "bar");

    state.select(Selection::Thread(main));

    assert_eq!(state.composed().text.text, "");

    let projects = state.projects();

    state.select(Selection::Project(projects[0]));

    state.composed_mut().text = TextEdit::new("baz");

    state.select(Selection::Project(projects[1]));

    assert_eq!(state.composed().text.text, "baz");
  }

  #[test]
  fn triage() {
    let mut state = State::new();

    let project = ProjectId::generate();

    let threads = [ThreadId::generate(), ThreadId::generate()];

    state
      .model
      .apply(&Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      })
      .unwrap();

    for id in threads {
      state
        .model
        .apply(&Event::ThreadCreated {
          id,
          parent: None,
          pending: false,
          project,
          title: "bar".into(),
          worktree: "/foo/bar".into(),
        })
        .unwrap();
    }

    let recording = Recording::new(&mut state);

    let [first, second] = threads;

    state.select(Selection::Thread(first));

    state.triage(Bulk::Archive, &[first]);

    assert_eq!(state.selection, Selection::Thread(second));

    let (_, at) = state.undo.clone().unwrap();

    assert!(state.undo(at + Undo::DURATION - 1));

    assert!(!state.undo(at));

    state.bulk(Bulk::Snooze, &[first], Some(Timestamp::from(1)));

    let (_, at) = state.undo.clone().unwrap();

    assert!(!state.undo(at + Undo::DURATION));

    state.receive(
      Message::Reply {
        command: Command::SnoozeThread {
          thread: first,
          until: Some(Timestamp::from(1)),
        },
        result: Err("foo".into()),
      },
      0,
    );

    assert_eq!(state.undo, None);

    recording.requests([
      Request::Command(Command::ArchiveThread {
        archived: true,
        thread: first,
      }),
      Request::Command(Command::ArchiveThread {
        archived: false,
        thread: first,
      }),
      Request::Command(Command::SnoozeThread {
        thread: first,
        until: Some(Timestamp::from(1)),
      }),
    ]);

    let mut drawer = Drawer::default();

    drawer.add(Terminal::canned(1, ""));

    state.drawers.insert(second, drawer);

    for dialog in [
      Dialog::Confirm(Confirm::CloseTerminal {
        id: 1,
        thread: first,
      }),
      Dialog::Rewind(RunId::generate()),
    ] {
      state.dialog = Some(dialog);

      state.select(Selection::Thread(second));

      assert!(state.dialog.is_none());
    }

    state.composed_mut().text = TextEdit::new("foo");

    state.dialog = Some(Dialog::Confirm(Confirm::DeleteThreads(vec![second])));

    state.drawers.insert(second, Drawer::default());

    state.deliver(Event::ThreadDeleted { id: second });

    assert!(state.dialog.is_none());

    assert_eq!(state.selection, Selection::Thread(first));

    assert!(!state.drafts.contains_key(&DraftKey::Thread(second)));

    assert!(state.drawers.is_empty());

    state.deliver(Event::ThreadDeleted { id: first });

    assert_eq!(state.selection, Selection::Project(project));
  }

  #[test]
  fn bulk() {
    let mut state = State::new();

    let project = ProjectId::generate();

    state
      .model
      .apply(&Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      })
      .unwrap();

    for _ in 0..3 {
      state
        .model
        .apply(&Event::ThreadCreated {
          id: ThreadId::generate(),
          parent: None,
          pending: false,
          project,
          title: "bar".into(),
          worktree: "/foo/bar".into(),
        })
        .unwrap();
    }

    let recording = Recording::new(&mut state);

    let [first, second, third] = state.row_threads()[..] else {
      panic!("expected three rows");
    };

    let archive = |thread: ThreadId| Command::ArchiveThread {
      archived: true,
      thread,
    };

    let refuse = |state: &mut State, thread: ThreadId| {
      state.receive(
        Message::Reply {
          command: archive(thread),
          result: Err("foo".into()),
        },
        0,
      );

      state.error.take()
    };

    let notice =
      |state: &State| state.undo.as_ref().map(|(undo, _)| undo.notice());

    state.select(Selection::Thread(third));

    state.pick_one(second);

    assert_eq!(state.picked(), [second, third]);

    state.triage(Bulk::Pin, &[first]);

    assert_eq!(state.picked(), [second, third]);

    state.bulk(Bulk::Archive, &[first, second, third], None);

    assert_eq!(state.selection, Selection::Project(project));

    assert_eq!(state.picked(), []);

    assert_eq!(notice(&state).as_deref(), Some("Archived 3,"));

    assert_eq!(
      refuse(&mut state, second).as_deref(),
      Some("Could not archive 1 of 3 threads: foo"),
    );

    assert_eq!(notice(&state).as_deref(), Some("Archived 2,"));

    state.receive(
      Message::Reply {
        command: archive(first),
        result: Ok(Response::Done),
      },
      0,
    );

    assert_eq!(
      refuse(&mut state, third).as_deref(),
      Some("Could not archive 2 of 3 threads: foo"),
    );

    assert_eq!(refuse(&mut state, third).as_deref(), Some("foo"));

    assert_eq!(notice(&state).as_deref(), Some("Archived,"));

    state.select(Selection::Thread(second));

    state.bulk(Bulk::Settle, &[second, third], None);

    assert_eq!(state.selection, Selection::Thread(first));

    state.pick_through(third);

    assert_eq!(state.picked(), [first, second, third]);

    state.deliver(Event::ThreadDeleted { id: second });

    assert_eq!(state.picked(), [first, third]);

    recording.requests(
      [Command::PinThread {
        pinned: true,
        thread: first,
      }]
      .into_iter()
      .chain([first, second, third].map(archive))
      .chain([second, third].map(|thread| Command::CloseThread { thread }))
      .map(Request::Command),
    );
  }

  #[test]
  fn unsent() {
    let mut state = State::new();

    scene::demo(&mut state);

    let main = state.thread().unwrap();

    let attachment = "/foo".parse::<Attachment>().unwrap();

    let unsent = |text: &str, thread: Option<ThreadId>| match thread {
      Some(thread) => Message::Reply {
        command: Command::Send {
          attachments: vec![attachment.clone()],
          harness: None,
          mode: SendMode::Fresh,
          text: text.parse().unwrap(),
          thread,
        },
        result: Err("bar".into()),
      },
      None => Message::Unsent {
        draft: DraftKey::Hero,
        error: "bar".into(),
        prompt: Prompt {
          attachments: vec![attachment.clone()],
          fresh: false,
          text: text.into(),
        },
      },
    };

    state.receive(unsent("foo", Some(main)), 0);

    assert_eq!(state.error.as_deref(), Some("Message not sent: bar"));

    assert_eq!(state.composed().text.text, "foo");

    assert_eq!(state.composed().attachments, vec![attachment.clone()]);

    assert!(state.fresh());

    state.composed_mut().attachments.clear();

    state.composed_mut().text = TextEdit::new("baz");

    state.receive(unsent("foo", Some(main)), 0);

    assert_eq!(state.composed().text.text, "foo\n\nbaz");

    assert_eq!(state.composed().attachments, vec![attachment.clone()]);

    state.receive(unsent("foo", None), 0);

    state.receive(unsent("qux", None), 0);

    state.select(Selection::None);

    assert_eq!(state.composed().text.text, "qux\n\nfoo");

    assert_eq!(
      state.composed().attachments,
      [attachment.clone(), attachment.clone()]
    );

    let recording = Recording::new(&mut state);

    let project = state.hero().unwrap();

    let placement = Placement::Worktree {
      base: Some("foo".into()),
    };

    state.placement.set(project, placement.clone());

    state.submit(false, &mut Tx::default());

    recording.requests([Request::Create(NewThread {
      config: BTreeMap::new(),
      draft: DraftKey::Hero,
      harness: "claude-code".parse().unwrap(),
      placement: placement.clone(),
      project,
      prompt: Prompt {
        attachments: vec![attachment.clone(), attachment],
        fresh: false,
        text: "qux\n\nfoo".into(),
      },
    })]);

    assert_eq!(state.placement(project), placement);

    let created = || Message::Created {
      draft: DraftKey::Hero,
      thread: main,
    };

    state.select(Selection::Automations);

    state.receive(created(), 0);

    assert_eq!(state.selection, Selection::Automations);

    state.receive(
      Message::Unsent {
        draft: DraftKey::Automation,
        error: "bar".into(),
        prompt: Prompt {
          attachments: Vec::new(),
          fresh: false,
          text: AutomationDraft::setup(
            "foo",
            &"bar".parse().unwrap(),
            &BTreeMap::new(),
          ),
        },
      },
      0,
    );

    assert_eq!(state.composed().text.text, "foo");

    state.select(Selection::None);

    state.receive(created(), 0);

    assert_eq!(state.selection, Selection::Thread(main));
  }

  #[test]
  fn edit() {
    let mut state = State::new();

    scene::demo(&mut state);

    let thread = state.thread().unwrap();

    let runs = state
      .model
      .runs_of(thread)
      .map(|(id, run)| (id, run.prompt.clone(), run.state.clone()))
      .collect::<Vec<(RunId, String, RunState)>>();

    let (run, prompt, _) = runs[0].clone();

    let recording = Recording::new(&mut state);

    state.composed_mut().text = TextEdit::new("foo");

    state.edit(run);

    assert!(state.dialog.is_none());

    assert_eq!(state.error.take().as_deref(), Some(REWIND_BUSY));

    for (id, _, run) in &runs {
      if matches!(run, RunState::Queued | RunState::Running) {
        state
          .model
          .apply(&Event::RunFailed {
            id: *id,
            message: "bar".into(),
            transcript: Transcript::default(),
          })
          .unwrap();
      }
    }

    state.edit(run);

    assert_matches!(state.dialog, Some(Dialog::Rewind(id)) if id == run);

    state.rewind(run, true, &mut Tx::default());

    assert!(state.dialog.is_none());

    assert_eq!(state.composed().text.text, format!("{prompt}\n\nfoo"));

    recording
      .requests([Request::Command(Command::Rewind { files: true, run })]);

    let attached = RunId::generate();

    for event in [
      Event::RunQueued {
        attachments: vec!["/foo".parse().unwrap()],
        fresh: false,
        id: attached,
        origin: Origin::User,
        prompt: "bar".into(),
        steer: false,
        thread,
      },
      Event::RunFailed {
        id: attached,
        message: "bar".into(),
        transcript: Transcript::default(),
      },
    ] {
      state.model.apply(&event).unwrap();
    }

    state.rewind(attached, false, &mut Tx::default());

    recording.requests([Request::Command(Command::Rewind {
      files: false,
      run: attached,
    })]);

    assert_eq!(state.composed().attachments, ["/foo".parse().unwrap()]);
  }

  #[test]
  fn rewind_dialog_closes_with_its_turn() {
    let mut state = State::new();

    let (thread, runs) = turned(&mut state, &[&["foo"], &["bar"]]);

    state.edit(runs[1]);

    assert_matches!(state.dialog, Some(Dialog::Rewind(run)) if run == runs[1]);

    state.deliver(Event::ThreadRewound {
      run: runs[0],
      thread,
    });

    assert_matches!(state.dialog, None);
  }

  #[test]
  fn sample() {
    let mut state = State::new();

    scene::demo(&mut state);

    assert_eq!(state.sample(0), None);

    let recording = Recording::new(&mut state);

    assert_eq!(state.sample(0), Some(Duration::from_millis(2000)));
    assert_eq!(state.sample(500), Some(Duration::from_millis(1500)));
    assert_eq!(state.sample(2000), Some(Duration::from_millis(2000)));

    state.preferences.details = Visibility::Hidden;

    assert_eq!(state.sample(4000), None);

    recording.requests([
      Request::Command(Command::Machine),
      Request::Command(Command::Machine),
    ]);

    state.receive(Message::Mismatch(Skew::Newer), 0);

    assert_eq!(state.machine, None);
  }

  #[test]
  fn scenes_stay_offline() {
    for (name, scene) in scene::SCENES {
      let mut state = State::new();

      scene(&mut state);

      assert_eq!(state.mode, Mode::Scene, "{name}");

      state
        .model
        .check()
        .unwrap_or_else(|err| panic!("{name}: {err}"));
    }
  }

  #[test]
  fn listed() {
    let mut state = State::new();

    state.harnesses = ["foo", "bar", "baz", "qux", "quux"]
      .map(|name| HarnessInfo {
        label: name.to_uppercase(),
        ..HarnessInfo::local(name.parse().unwrap())
      })
      .into();

    for (harness, status, options) in [
      ("foo", ProbeStatus::Disabled, Vec::new()),
      ("bar", ProbeStatus::Unauthenticated, Vec::new()),
      ("baz", ProbeStatus::Missing, Vec::new()),
      ("qux", ProbeStatus::Checking, Vec::new()),
      (
        "quux",
        ProbeStatus::Checking,
        vec![ConfigOption {
          category: None,
          current: "foo".into(),
          id: "bar".into(),
          name: "baz".into(),
          values: Vec::new(),
        }],
      ),
    ] {
      state
        .model
        .apply(&Event::HarnessProbed {
          harness: harness.parse().unwrap(),
          probe: Probe {
            account: None,
            auth: Vec::new(),
            message: None,
            options,
            status,
            support: None,
            version: None,
          },
        })
        .unwrap();
    }

    assert_eq!(
      state.listed(),
      ["quux", "bar", "qux"]
        .map(|name| name.parse::<HarnessName>().unwrap())
        .iter()
        .collect::<Vec<&HarnessName>>(),
    );

    state.choices.choose("baz".parse().unwrap());

    assert_eq!(
      state.listed(),
      ["quux", "bar", "baz", "qux"]
        .map(|name| name.parse::<HarnessName>().unwrap())
        .iter()
        .collect::<Vec<&HarnessName>>(),
    );

    assert_eq!(state.label(&"bar".parse().unwrap()), "BAR");

    assert_eq!(state.label(&"corge".parse().unwrap()), "corge");
  }

  #[test]
  fn providers() {
    let mut state = State::new();

    let recording = Recording::new(&mut state);

    let change =
      |key: &str, value: Option<SettingValue>| mikage_protocol::Change {
        key: key.parse().unwrap(),
        scope: mikage_protocol::Scope::Global,
        value,
      };

    state.builtins = vec![HarnessInfo {
      builtin: true,
      enabled: false,
      label: "Foo".into(),
      program: "foo".into(),
      ..HarnessInfo::local("foo".parse().unwrap())
    }];

    state.list_harnesses();

    state.add_provider();

    state.add_next();

    let adding = state.adding_mut();

    assert_eq!(
      (adding.id.text.as_str(), adding.instance.label.text.as_str()),
      ("foo-2", "Foo 2"),
    );

    adding.id = TextEdit::new("foo");

    state.add_next();

    let adding = state.adding_mut();

    assert_eq!(
      (&adding.step, adding.instance.phase.refusal()),
      (&AddStep::Identity, Some("`foo` already exists.")),
    );

    adding.id = TextEdit::new("bar");

    state.add_next();

    let live = mem::replace(&mut state.connection, Connection::Unreachable);

    state.add_next();

    assert_eq!(state.adding_mut().id.text, "bar");

    state.connection = live;

    state.add_next();

    let added = vec![
      change("harness.bar.base", Some("foo".into())),
      change("harness.bar.label", Some("Foo 2".into())),
      change("harness.bar.enabled", Some(SettingValue::Bool(true))),
    ];

    let add = Command::ConfigureSettings {
      changes: added.clone(),
    };

    state.reply(add.clone(), Err("baz".into()));

    let adding = state.adding_mut();

    assert_eq!(
      (adding.id.text.as_str(), adding.instance.phase.refusal()),
      ("bar", Some("baz")),
    );

    state.add_next();

    state.reply(add.clone(), Ok(Response::Done));

    assert!(state.dialog.is_none());

    let bar = "bar".parse::<HarnessName>().unwrap();

    assert_eq!(state.provider, Some(bar.clone()));

    for change in added
      .into_iter()
      .chain([change("harness.bar.option.model", Some("baz".into()))])
    {
      state.model.apply(&change.into()).unwrap();
    }

    state.list_harnesses();

    *state.edit_instance(&bar).variable(0) = Variable {
      hidden: SecretInput::new("quux"),
      ..Variable::stored("QUX")
    };

    state.save_instance();

    let save = Command::ConfigureSettings {
      changes: vec![change("harness.bar.secret.QUX", Some("quux".into()))],
    };

    state.reply(save.clone(), Err("foo".into()));

    let instance = state.edit_instance(&bar);

    assert_eq!(
      (
        instance.phase.refusal(),
        instance.variables[0].hidden.expose_secret(str::to_owned),
      ),
      (Some("foo"), "quux".into()),
    );

    state.save_instance();

    state.reply(save.clone(), Ok(Response::Done));

    let instance = state.edit_instance(&bar);

    assert_eq!(
      (
        &instance.phase,
        instance.variables[0].hidden.expose_secret(str::to_owned),
      ),
      (&FormPhase::Editing, String::new()),
    );

    recording
      .requests([add.clone(), add, save.clone(), save].map(Request::Command));

    state.toggle_enabled(&"foo".parse().unwrap());

    state.toggle_enabled(&"bar".parse().unwrap());

    state.confirm(
      Confirm::Provider {
        action: ProviderAction::Reset,
        harness: "bar".parse().unwrap(),
      },
      &mut Tx::default(),
    );

    state.confirm(
      Confirm::Provider {
        action: ProviderAction::Remove,
        harness: "bar".parse().unwrap(),
      },
      &mut Tx::default(),
    );

    recording.requests([
      Request::Command(Command::ConfigureSettings {
        changes: vec![change(
          "harness.foo.enabled",
          Some(SettingValue::Bool(true)),
        )],
      }),
      Request::Command(Command::ConfigureSettings {
        changes: vec![change("harness.bar.enabled", None)],
      }),
      Request::Command(Command::ConfigureSettings {
        changes: vec![
          change("harness.bar.base", None),
          change("harness.bar.enabled", None),
          change("harness.bar.label", None),
        ],
      }),
      Request::Command(Command::ConfigureSettings {
        changes: vec![
          change("harness.bar.base", None),
          change("harness.bar.enabled", None),
          change("harness.bar.label", None),
          change("harness.bar.option.model", None),
        ],
      }),
    ]);
  }

  #[test]
  fn locate() {
    #[track_caller]
    fn case(state: &State, url: &str, expected: Option<(&str, &str)>) {
      assert_eq!(
        state.locate(url).map(|target| (
          target.path.to_string(),
          state.relative(state.thread(), &target.path).to_string()
        )),
        expected.map(|(full, relative)| (full.into(), relative.into())),
      );
    }

    let mut state = State::new();

    scene::demo(&mut state);

    let worktree = state.model.threads()[&state.thread().unwrap()]
      .worktree
      .clone();

    let bar = worktree.join("bar.rs");

    case(&state, "/foo/bar.rs", Some(("/foo/bar.rs", "/foo/bar.rs")));
    case(
      &state,
      "file:///foo/bar.rs#L1",
      Some(("/foo/bar.rs", "/foo/bar.rs")),
    );
    case(
      &state,
      "/foo/bar.rs:1:2",
      Some(("/foo/bar.rs", "/foo/bar.rs")),
    );
    case(&state, "bar.rs", Some((bar.as_str(), "bar.rs")));
    case(&state, "bar.rs:12", Some((bar.as_str(), "bar.rs")));
    case(&state, "https://foo.com/bar", None);
    case(&state, "mailto:foo", None);
    case(&state, "#bar", None);

    assert_eq!(
      state.locate("bar.rs:12:3"),
      Some(
        Target::new(bar)
          .position(Position::new(12, Some(3)))
          .root(Some(worktree)),
      ),
    );

    assert_eq!(
      state.locate("/foo/bar.rs#L12"),
      Some(Target::new("/foo/bar.rs").position(Position::new(12, None))),
    );
  }

  #[test]
  fn markdown() {
    let mut state = State::new();

    scene::demo(&mut state);

    assert_eq!(
      state.markdown(state.thread().unwrap()),
      indoc! {"
        # Port sidebar to SplitView

        ## You

        Port the sidebar to SplitView and draw thread status with our own glyphs.

        ## Agent

        `RowStatus::Other` already takes a custom glyph, so the rows can keep their layout.

        Done. [sidebar.rs](crates/mikage-ui/src/sidebar.rs) is a `SplitView` now, and rows draw their status through `RowStatus::Other`, so the glyphs match the rest of the app.

        ```rust
        SplitView::new(main)
          .sidebar(&s.sidebar, |s| &mut s.sidebar, sidebar(s, &k))
          .build(&k)
        ```

        The pane springs open on `GLIDE` and keeps its width between launches.

        ## You

        Now make rows re-sort when a thread starts waiting, with a spring.
      "},
    );
  }

  #[test]
  fn receive() {
    let mut state = State::new();

    state.connection = Connection::Booting(Boot::Connecting);

    state.stop(RunId::generate(), 0);

    assert_eq!(state.error, None);

    state.receive(Message::Connected(Arc::new(Foo)), 0);

    assert_eq!(state.error, None);

    let session = SessionId::generate();

    let thread = ThreadId::generate();

    let run = RunId::generate();

    state.receive(
      Message::Notification(Notification::Update(Update {
        event: AgentEvent::MessageChunk { text: "foo".into() },
        run,
        session,
      })),
      0,
    );

    assert_eq!(
      state.streams[&run].items(),
      [Item::Message { text: "foo".into() }],
    );

    state.receive(
      Message::Notification(Notification::Tail(Tail {
        run,
        session,
        transcript: Transcript::from(vec![Item::Message {
          text: "bar".into(),
        }]),
      })),
      0,
    );

    assert_eq!(
      state.streams[&run].items(),
      [Item::Message { text: "bar".into() }],
    );

    state.deliver(Event::RunStarted {
      id: RunId::generate(),
      prompt: "foo".into(),
      session,
    });

    assert_eq!(
      state.error.take(),
      Some(format!("session `{session}` not found")),
    );

    state.receive(Message::Select(Selection::Thread(thread)), 0);

    assert_eq!(state.selection, Selection::Thread(thread));

    state.receive(Message::Disconnected, 0);

    assert_eq!(
      state.notice(),
      Some("Lost connection to the mikage server."),
    );

    assert!(state.offline());

    state.receive(Message::Connected(Arc::new(Foo)), 0);

    assert_eq!(state.error, None);

    assert!(!state.offline());

    state.receive(Message::Mismatch(Skew::Newer), 0);

    assert_eq!(
      state.notice(),
      Some(
        "The mikage server is a newer build than this app. Update the app to \
         connect."
      ),
    );

    state.receive(Message::Mismatch(Skew::Older), 0);

    assert_eq!(
      state.notice(),
      Some(
        "The mikage server is an older build than this app. Restart it to \
         connect."
      ),
    );

    assert!(state.offline());

    state.receive(Message::Connected(Arc::new(Foo)), 0);

    assert_eq!(state.error, None);
  }

  #[test]
  fn error_outlives_an_outage() {
    let mut state = State::new();

    state.receive(Message::Connected(Arc::new(Foo)), 0);

    state.receive(Message::Error("foo".into()), 0);

    state.receive(Message::Disconnected, 0);

    assert_eq!(
      state.notice(),
      Some("Lost connection to the mikage server."),
    );

    state.dismiss();

    assert_eq!(state.notice(), Some("foo"));

    state.receive(Message::Connected(Arc::new(Foo)), 0);

    assert_eq!(state.notice(), Some("foo"));
  }

  #[test]
  fn unread() {
    let mut state = State::new();

    let (thread, runs) = turned(&mut state, &[&[]]);

    let recording = Recording::default();

    state.preferences.inspector = Visibility::Shown;

    let options = state.diff.options.clone();

    state.receive(Message::Connected(recording.remote()), 0);

    recording.requests([
      Request::Command(Command::ViewThread {
        run: runs[0],
        thread,
      }),
      Request::Command(Command::Diff { options, thread }),
    ]);

    state.preferences.inspector = Visibility::Hidden;

    state.receive(Message::Disconnected, 0);

    state.receive(Message::Connected(recording.remote()), 0);

    recording.requests([Request::Command(Command::ViewThread {
      run: runs[0],
      thread,
    })]);
  }

  #[test]
  fn persist() {
    fn state() -> State {
      let mut state = State::new();

      state.editors = vec![Editor::Zed, Editor::Cursor];

      state
    }

    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path()).unwrap().join("foo.json");

    let mut saved = state();

    saved.restore(path.clone());

    saved.persist();

    assert!(!path.exists());

    saved.preferences.appearance = Appearance::Light;

    saved.choose_theme("dusk", None);

    saved.choose_theme("paper", None);

    saved.preferences.editor = Some("Cursor".into());

    saved.preferences.send_key = SendKey::CommandEnter;

    saved.preferences.follow_up = FollowUp::Queue;

    saved.preferences.grouping = Grouping::Flat;

    saved.notify_by(NotificationMode::Sound);

    let project = ProjectId::generate();

    saved.fold(project);

    saved.preferences.sidebar = Visibility::Hidden;

    saved.preferences.split = true;

    saved.preferences.text_size = TextSize::Large;

    let thread = ThreadId::generate();

    saved.preferences.pick(thread, Scope::Latest);

    saved.preferences.inspector_width = 400.0;

    saved.resizing = Some(Divider::Inspector);

    saved.persist();

    assert!(!path.exists());

    saved.resizing = None;

    saved.preferences.sidebar_width = 300.0;

    saved.persist();

    let mut restored = state();

    restored.restore(path.clone());

    assert_eq!(
      restored.preferences,
      Preferences {
        appearance: Appearance::Light,
        collapsed_projects: [project].into(),
        dark_theme: "dusk".into(),
        details: Visibility::Shown,
        editor: Some("Cursor".into()),
        file_tree: Visibility::Hidden,
        follow_up: FollowUp::Queue,
        grouping: Grouping::Flat,
        ignore_whitespace: true,
        inspector: Visibility::Hidden,
        inspector_width: 400.0,
        latest_release: None,
        light_theme: "paper".into(),
        notifications: NotificationMode::Sound,
        project_scope: None,
        scope: Scope::Latest,
        scopes: [(thread, Scope::Latest)].into(),
        send_key: SendKey::CommandEnter,
        sidebar: Visibility::Hidden,
        sidebar_width: 300.0,
        split: true,
        test_files: Visibility::Shown,
        text_size: TextSize::Large,
        update_check: UpdateCheck::Daily,
        update_checked: None,
        wrap: true,
      },
    );

    assert_eq!(restored.diff.state.mode(), DiffMode::Split);

    assert_eq!(restored.editor(), Some(Editor::Cursor));

    restored.editors.pop();

    assert_eq!(restored.editor(), Some(Editor::Zed));

    assert_eq!(restored.preferences.editor, Some("Cursor".into()));

    std::fs::write(&path, "foo").unwrap();

    let mut broken = state();

    broken.restore(path.clone());

    assert_eq!(
      broken.error,
      Some(format!("failed to parse settings `{path}`")),
    );
  }

  #[test]
  fn updates() {
    fn version(text: &str) -> Version {
      text.parse().unwrap()
    }

    fn check(state: &mut State, latest: Option<&str>, now: i64) {
      state.releases = Some(Arc::new(Canned(latest.map(version))));

      state.check(now);

      assert_eq!(
        (state.updates, state.preferences.update_checked),
        (Updates::Checking, Some(now)),
      );

      assert!(!state.due(now + State::DAY));

      let message = state.receiver.try_recv().unwrap();

      state.receive(message, now);
    }

    let mut state = State::new();

    state.version = version("1.2.3");

    state.check(0);

    assert_eq!(state.updates, Updates::Idle);

    assert!(!state.due(0));

    check(&mut state, Some("1.3.0"), 1);

    assert_eq!(
      (state.updates, state.update()),
      (Updates::Checked, Some(version("1.3.0"))),
    );

    assert!(!state.due(State::DAY));

    assert!(state.due(State::DAY + 1));

    assert!(state.due(0));

    state.preferences.update_check = UpdateCheck::Manual;

    assert!(!state.due(State::DAY + 1));

    state.version = version("1.3.0");

    assert_eq!(state.update(), None);

    check(&mut state, None, 2);

    assert_eq!(
      (state.updates, state.preferences.latest_release),
      (Updates::Idle, Some(version("1.3.0"))),
    );
  }

  #[test]
  fn persist_keymap() {
    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path()).unwrap().join("foo.json");

    let mut saved = State::new();

    saved.restore_keymap(path.clone());

    saved.persist_keymap();

    assert!(!path.exists());

    saved.bind(Action::ToggleSidebar, Binding::Key(Chord::command('e')));

    saved.bind(Action::OpenUsage, Binding::Unassigned);

    saved.persist_keymap();

    assert_eq!(
      std::fs::read_to_string(&path).unwrap(),
      indoc! {r#"
        {
          "open-usage": null,
          "toggle-sidebar": "mod+e"
        }
      "#},
    );

    let mut restored = State::new();

    restored.restore_keymap(path.clone());

    assert_eq!(restored.keymap, saved.keymap);

    std::fs::write(&path, "foo").unwrap();

    let mut broken = State::new();

    broken.restore_keymap(path.clone());

    assert_eq!(
      (&broken.keymap, broken.keymap_problems.as_slice()),
      (
        &Keymap::default(),
        [format!(
          "failed to parse keybindings `{path}`: expected ident at line 1 \
           column 2",
        )]
        .as_slice(),
      ),
    );

    broken.bind(Action::OpenUsage, Binding::Unassigned);

    broken.persist_keymap();

    assert_eq!(
      (
        broken.keymap_problems.as_slice(),
        std::fs::read_to_string(&path).unwrap().as_str(),
      ),
      (
        [].as_slice(),
        indoc! {r#"
          {
            "open-usage": null
          }
        "#},
      ),
    );
  }

  #[test]
  fn persist_drafts() {
    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path()).unwrap().join("foo.json");

    let mut saved = State::new();

    scene::demo(&mut saved);

    let thread = saved.thread().unwrap();

    saved.restore_drafts(path.clone());

    assert!(!saved.persist_drafts(0));

    saved.composed_mut().text = TextEdit::new("fo");

    let attachment = "/bar".parse::<Attachment>().unwrap();

    saved.attach([attachment.clone()]);

    let comment = comment("baz");

    saved.review_mut(thread).comments.push(comment.clone());

    assert!(saved.persist_drafts(0));

    saved.composed_mut().fresh = true;

    saved.composed_mut().text = TextEdit::new("foo");

    assert!(saved.persist_drafts(200));

    assert!(saved.persist_drafts(499));

    assert!(!path.exists());

    assert!(!saved.persist_drafts(500));

    assert_eq!(
      std::fs::read_to_string(&path).unwrap(),
      formatdoc! {r#"
        {{
          "comments": {{
            "{thread}": [
              {{
                "id": "{}",
                "quote": {{
                  "before": false,
                  "lines": [
                    {{
                      "kind": "added",
                      "line": 1,
                      "text": "```"
                    }},
                    {{
                      "kind": "added",
                      "line": 2,
                      "text": "bar"
                    }}
                  ],
                  "path": "foo.md",
                  "scope": "changes"
                }},
                "text": "baz"
              }}
            ]
          }},
          "hero": null,
          "threads": {{
            "{thread}": {{
              "attachments": [
                "/bar"
              ],
              "fresh": true,
              "text": "foo"
            }}
          }}
        }}
      "#, comment.id},
    );

    saved.select(Selection::None);

    saved.composed_mut().text = TextEdit::new("baz");

    saved.drafts.insert(
      DraftKey::Thread(ThreadId::generate()),
      Draft::from(Prompt {
        attachments: Vec::new(),
        fresh: false,
        text: "qux".into(),
      }),
    );

    saved.quit(&mut Tx::default());

    let mut restored = State::new();

    restored.model = saved.model.clone();

    restored.restore_drafts(path.clone());

    assert_eq!(restored.composed().text.text, "baz");

    restored.receive(Message::Connected(Arc::new(Foo)), 0);

    restored.select(Selection::Thread(thread));

    assert_eq!(restored.composed().text.text, "foo");

    assert_eq!(restored.composed().attachments, [attachment]);

    assert_eq!(restored.composed().review.comments, [comment]);

    assert_eq!(
      restored.drafts.keys().copied().collect::<Vec<DraftKey>>(),
      [DraftKey::Hero, DraftKey::Thread(thread)],
    );

    std::fs::write(&path, "foo").unwrap();

    let mut broken = State::new();

    broken.restore_drafts(path.clone());

    assert_eq!(
      broken.error,
      Some(format!("failed to parse drafts `{path}`"))
    );
  }

  #[test]
  fn sweep() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let attachments = Attachments::open(data).unwrap();

    let [draft, run, saved, unused] =
      [(); 4].map(|()| attachments.save("foo", b"bar").unwrap());

    let mut state = State::new();

    scene::demo(&mut state);

    let id = RunId::generate();

    state
      .model
      .apply(&Event::RunQueued {
        attachments: vec![run.clone()],
        fresh: false,
        id,
        origin: Origin::User,
        prompt: String::new(),
        steer: false,
        thread: state.thread().unwrap(),
      })
      .unwrap();

    state.edit_queued(id);

    *state.composed_mut() = Draft::default();

    state.attach([draft.clone()]);

    let path = data.join("baz");

    state.restore_drafts(path.clone());

    state.attachments = Some(attachments);

    Drafts {
      comments: BTreeMap::new(),
      hero: Some(Prompt {
        attachments: vec![saved.clone()],
        ..Prompt::default()
      }),
      threads: BTreeMap::new(),
    }
    .save(&path)
    .unwrap();

    for (error, expected) in [(Some("qux".into()), true), (None, false)] {
      state.connection = Connection::Booting(Boot::Connecting);

      state.error = error;

      state.receive(Message::Connected(Arc::new(Foo)), i64::MAX);

      assert_eq!(
        [&draft, &run, &saved, &unused].map(|kept| kept.path().exists()),
        [true, true, true, expected],
      );
    }
  }

  #[test]
  fn pin() {
    let mut state = State::new();

    scene::demo(&mut state);

    let recording = Recording::new(&mut state);

    let (thread, _) = *state.recent(Shelf::Active).last().unwrap();

    state.triage(Bulk::Pin, &[thread]);

    state
      .model
      .apply(&Event::ThreadPinned { id: thread })
      .unwrap();

    assert_eq!(state.recent(Shelf::Active)[0].0, thread);

    state.triage(Bulk::Unpin, &[thread]);

    recording.requests([
      Request::Command(Command::PinThread {
        pinned: true,
        thread,
      }),
      Request::Command(Command::PinThread {
        pinned: false,
        thread,
      }),
    ]);
  }

  #[test]
  fn question() {
    let mut state = State::new();

    scene::question(&mut state);

    let recording = Recording::new(&mut state);

    let (question, _) = state.question().unwrap();

    assert_eq!(state.approval(), None);

    assert!(!state.pick(3));

    assert!(state.pick(1));

    recording.requests([Request::Command(Command::Resolve {
      approval: question,
      response: ApprovalResponse::Selected {
        option: "7272".into(),
      },
    })]);

    let mut state = State::new();

    scene::question_input(&mut state);

    let recording = Recording::new(&mut state);

    let (question, _) = state.question().unwrap();

    let thread = state.thread().unwrap();

    state.review_mut(thread).comments.push(comment("bar"));

    state.composed_mut().text = TextEdit::new("foo");

    state.submit(false, &mut Tx::default());

    assert_eq!(state.composed().text.text, "");

    assert_eq!(state.review(thread).comments.len(), 1);

    let answer = Command::Resolve {
      approval: question,
      response: ApprovalResponse::Answered { text: "foo".into() },
    };

    recording.requests([Request::Command(answer.clone())]);

    state.receive(
      Message::Reply {
        command: answer,
        result: Err("bar".into()),
      },
      0,
    );

    assert_eq!(state.composed().text.text, "foo");

    state.receive(Message::Disconnected, 0);

    state.submit(false, &mut Tx::default());

    assert_eq!(state.composed().text.text, "foo");

    let mut state = State::new();

    scene::question_input(&mut state);

    let thread = state.thread();

    let (question, _) = state.question().unwrap();

    state.select(Selection::None);

    state.composed_mut().text = TextEdit::new("foo");

    state.select(Selection::Inbox);

    state.cursor = thread;

    assert_eq!(state.question().map(|(id, _)| id), Some(question));

    assert_eq!(state.composed().text.text, "");

    state.composed_mut().text = TextEdit::new("bar");

    state.deliver(Event::SessionEnded {
      id: state.model.approvals()[&question].session,
    });

    assert_ne!(state.composed().text.text, "bar");

    state.select(Selection::Thread(thread.unwrap()));

    assert_eq!(state.composed().text.text, "bar");

    state.select(Selection::None);

    assert_eq!(state.composed().text.text, "foo");

    let mut state = State::new();

    scene::approval(&mut state);

    assert_eq!(state.question(), None);

    assert_ne!(state.approval(), None);
  }

  #[test]
  fn quote() {
    let mut state = State::new();

    state.quote("foo\n\nbar  \n");

    assert_eq!(state.composed().text.text, "> foo\n>\n> bar\n\n");

    state.composed_mut().text = TextEdit::new(" baz ");

    state.quote("foo");

    assert_eq!(state.composed().text.text, "> foo\n\nbaz");
  }

  #[test]
  fn rename() {
    let mut state = State::new();

    scene::demo(&mut state);

    let recording = Recording::new(&mut state);

    let thread = state.thread().unwrap();

    let mut tx = Tx::default();

    state.rename(thread, Place::Sidebar, &mut tx);

    assert_eq!(
      state
        .renaming(thread, Place::Sidebar)
        .map(TextEdit::selected),
      Some("Port sidebar to SplitView"),
    );

    state.commit_rename();

    state.rename(thread, Place::Header, &mut tx);

    state.renaming.as_mut().unwrap().title = TextEdit::new(" foo ");

    state.commit_rename();

    state.rename(thread, Place::Header, &mut tx);

    state.renaming.as_mut().unwrap().title = TextEdit::new(" ");

    state.commit_rename();

    assert!(state.renaming.is_none());

    assert_eq!(
      state.error.as_deref(),
      Some("Thread title cannot be empty."),
    );

    recording.requests([Request::Command(Command::RenameThread {
      thread,
      title: "foo".into(),
    })]);
  }

  #[test]
  fn resize() {
    let mut state = State::new();

    let mut resize = |divider: Divider, width: f32| {
      state.resizing = Some(divider);

      match divider {
        Divider::Inspector => state.resize_inspector(width, 1440.0),
        Divider::Sidebar => state.resize_sidebar(width, 1440.0),
      }

      (
        state.preferences.sidebar,
        state.preferences.sidebar_width,
        state.preferences.inspector_width,
        state.resizing,
      )
    };

    assert_eq!(
      resize(Divider::Sidebar, 100.0),
      (Visibility::Shown, 208.0, 540.0, Some(Divider::Sidebar)),
    );

    assert_eq!(
      resize(Divider::Sidebar, 1000.0),
      (Visibility::Shown, 800.0, 540.0, Some(Divider::Sidebar)),
    );

    assert_eq!(
      resize(Divider::Sidebar, 300.0),
      (Visibility::Shown, 300.0, 540.0, Some(Divider::Sidebar)),
    );

    assert_eq!(
      resize(Divider::Inspector, 100.0),
      (Visibility::Shown, 300.0, 360.0, Some(Divider::Inspector)),
    );

    assert_eq!(
      resize(Divider::Inspector, 1200.0),
      (Visibility::Shown, 300.0, 779.0, Some(Divider::Inspector)),
    );

    assert_eq!(
      resize(Divider::Sidebar, 52.0),
      (Visibility::Shown, 208.0, 779.0, Some(Divider::Sidebar)),
    );

    assert_eq!(
      resize(Divider::Sidebar, 51.0),
      (Visibility::Hidden, 208.0, 779.0, None),
    );

    assert_eq!(
      resize(Divider::Inspector, 1200.0),
      (Visibility::Hidden, 208.0, 1008.0, Some(Divider::Inspector)),
    );

    assert_eq!(state.fit_sidebar(800.0), 208.0);
  }

  #[test]
  fn retry() {
    let mut state = State::new();

    scene::demo(&mut state);

    let thread = state.thread().unwrap();

    let (completed, _) = state
      .model
      .runs_of(thread)
      .find(|(_, run)| matches!(run.state, RunState::Completed { .. }))
      .unwrap();

    state.retry(completed);

    assert_eq!(state.error, None);

    let mut state = State::new();

    scene::failed(&mut state);

    let (failed, _) = state.model.last_run(state.thread().unwrap()).unwrap();

    state.retry(failed);

    assert_eq!(state.error.as_deref(), Some(OFFLINE));

    let recording = Recording::new(&mut state);

    let thread = state.thread().unwrap();

    let fresh = RunId::generate();

    for event in [
      Event::RunQueued {
        attachments: Vec::new(),
        fresh: true,
        id: fresh,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread,
      },
      Event::RunFailed {
        id: fresh,
        message: "bar".into(),
        transcript: Transcript::default(),
      },
    ] {
      state.model.apply(&event).unwrap();
    }

    state.retry(fresh);

    recording.requests([Request::Command(Command::Send {
      attachments: Vec::new(),
      harness: Some(state.active()),
      mode: SendMode::Fresh,
      text: "foo".parse().unwrap(),
      thread,
    })]);
  }

  #[test]
  fn stopping() {
    let mut state = State::new();

    scene::demo(&mut state);

    let run = state.running(state.thread().unwrap()).unwrap();

    state.stop(run, 0);

    assert_eq!(state.stopping, HashMap::new());

    state.stopping.insert(run, 0);

    assert!(state.stopping(run, STOP_TIMEOUT - 1));

    assert!(!state.stopping(run, STOP_TIMEOUT));

    assert!(!state.ignored(run, STOP_TIMEOUT - 1));

    assert!(state.ignored(run, STOP_TIMEOUT));

    state.receive(
      Message::Reply {
        command: Command::Stop { run },
        result: Err("foo".into()),
      },
      0,
    );

    assert_eq!(state.stopping, HashMap::new());

    state.stopping.insert(run, 0);

    state.deliver(Event::RunCompleted {
      id: run,
      stop_reason: StopReason::Cancelled,
      transcript: Transcript::default(),
    });

    assert_eq!(state.stopping, HashMap::new());
  }

  #[test]
  fn replayed_timing() {
    let mut state = State::new();

    let id = RunId::generate();

    state.receive(
      Message::Notification(Notification::Event(Record {
        at: Some(Timestamp::from(1)),
        event: Event::RunStarted {
          id,
          prompt: "foo".into(),
          session: SessionId::generate(),
        },
        sequence: 1,
      })),
      2,
    );

    assert_eq!(
      state.timings[&id],
      Timing {
        ended: None,
        started: 1,
      },
    );
  }

  #[test]
  fn submit() {
    let mut state = State::new();

    scene::hero(&mut state);

    state.composed_mut().text = TextEdit::new("foo");

    state.submit(false, &mut Tx::default());

    assert_eq!(state.composed().text.text, "foo");

    assert_eq!(state.error.as_deref(), Some(OFFLINE));

    let mut state = State::new();

    scene::queued(&mut state);

    let recording = Recording::new(&mut state);

    let thread = state.thread().unwrap();

    let queued = state
      .queued(thread)
      .into_iter()
      .map(|(run, data)| (run, data.prompt.clone()))
      .collect::<Vec<(RunId, String)>>();

    let long = "a".repeat(PromptText::MAX + 1);

    state.composed_mut().text = TextEdit::new(&long);

    state.submit(false, &mut Tx::default());

    assert_eq!(state.composed().text.text.len(), long.len());

    assert_eq!(
      state.error.as_deref(),
      Some(
        "Message not sent: prompt is 120001 characters; the limit is 120000"
      ),
    );

    for (text, follow_up, alternate) in [
      ("foo", FollowUp::Queue, false),
      ("bar", FollowUp::Queue, true),
      ("baz", FollowUp::Steer, true),
    ] {
      state.preferences.follow_up = follow_up;
      state.composed_mut().text = TextEdit::new(text);
      state.submit(alternate, &mut Tx::default());
      assert_eq!(state.composed().text.text, "");
    }

    let attachment = "/foo".parse::<Attachment>().unwrap();

    state.attach([attachment.clone()]);

    state.submit(false, &mut Tx::default());

    assert_eq!(state.composed().attachments, []);

    state.select(Selection::Automations);

    state.attach([attachment.clone()]);

    state.submit(false, &mut Tx::default());

    assert_eq!(
      state.composed().attachments,
      std::slice::from_ref(&attachment),
    );

    state.select(Selection::Thread(thread));

    let comment = comment("foo");

    state.attach([attachment.clone()]);

    state.composed_mut().review.comments.push(comment.clone());

    state.composed_mut().text = TextEdit::new(" /Clear ");

    state.submit(false, &mut Tx::default());

    assert!(state.fresh());

    assert_eq!(state.composed().text.text, "");

    state.composed_mut().text = TextEdit::new("bob");

    state.submit(true, &mut Tx::default());

    assert!(!state.fresh());

    state.edit_queued(queued[1].0);

    state.composed_mut().text = TextEdit::new("/clear");

    state.submit(false, &mut Tx::default());

    state.dequeue(queued[0].0);

    let send = |text: &str, mode: SendMode, attachments: Vec<Attachment>| {
      Request::Command(Command::Send {
        attachments,
        harness: Some(state.active()),
        mode,
        text: text.parse().unwrap(),
        thread,
      })
    };

    recording.requests([
      send("foo", SendMode::Queue, Vec::new()),
      send("bar", SendMode::Steer, Vec::new()),
      send("baz", SendMode::Queue, Vec::new()),
      send("", SendMode::Steer, vec![attachment.clone()]),
      send(
        &format!("bob\n\n{comment}"),
        SendMode::Fresh,
        vec![attachment],
      ),
      Request::Command(Command::EditRun {
        attachments: Vec::new(),
        run: queued[1].0,
        text: "/clear".parse().unwrap(),
      }),
      Request::Command(Command::Cancel { run: queued[0].0 }),
    ]);

    assert_eq!(
      queued
        .into_iter()
        .map(|(_, prompt)| prompt)
        .collect::<Vec<String>>(),
      ["Also cover the empty log.", "Then write up the numbers."],
    );
  }

  #[test]
  fn threads() {
    let mut state = State::new();

    scene::demo(&mut state);

    let titles = state
      .projects()
      .into_iter()
      .flat_map(|project| state.threads(project))
      .map(|(thread, status)| {
        (state.model.threads()[&thread].title.clone(), status)
      })
      .collect::<Vec<(String, Status)>>();

    assert_eq!(
      titles,
      [
        ("Fix flaky reconnect test".into(), Status::NeedsYou),
        ("Port sidebar to SplitView".into(), Status::Working),
        ("Bench log replay".into(), Status::Working),
        ("Profile replay allocations".into(), Status::Idle),
        ("Write release notes".into(), Status::Unread),
        ("Tidy error types".into(), Status::Idle),
        ("Fix og images".into(), Status::Failed),
        ("Migrate blog to markdown".into(), Status::Stopped),
      ],
    );

    let (tidy, project) = state
      .model
      .threads()
      .iter()
      .find(|(_, thread)| thread.title == "Tidy error types")
      .map(|(id, thread)| (*id, thread.project))
      .unwrap();

    let (child, session) = (ThreadId::generate(), SessionId::generate());

    for event in [
      Event::ThreadCreated {
        id: child,
        parent: Some(tidy),
        pending: false,
        project,
        title: "foo".into(),
        worktree: "/foo".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: state.active(),
        id: session,
        native: None,
        since: None,
        thread: child,
      },
      Event::RunStarted {
        id: RunId::generate(),
        prompt: "foo".into(),
        session,
      },
      Event::ApprovalRequested {
        detail: ToolDetail::default(),
        id: ApprovalId::generate(),
        input: false,
        options: Vec::new(),
        session,
        title: "bar".into(),
      },
    ] {
      state.model.apply(&event).unwrap();
    }

    assert_eq!(
      state
        .threads(project)
        .into_iter()
        .take(3)
        .map(|(thread, status)| {
          (state.model.threads()[&thread].title.clone(), status)
        })
        .collect::<Vec<(String, Status)>>(),
      [
        ("Fix flaky reconnect test".into(), Status::NeedsYou),
        ("Tidy error types".into(), Status::Idle),
        ("foo".into(), Status::NeedsYou),
      ],
    );

    assert_eq!(state.attention(), 2);
  }

  #[test]
  fn rows() {
    #[track_caller]
    fn case(state: &State, expected: &[&str]) {
      assert_eq!(
        state
          .rows()
          .into_iter()
          .map(|row| match row {
            Row::Project {
              collapsed,
              hidden,
              id,
            } => format!(
              "{} {collapsed} {hidden:?}",
              state.model.projects()[&id].name,
            ),
            Row::Thread(thread, _) =>
              state.model.threads()[&thread].title.clone(),
          })
          .collect::<Vec<String>>(),
        expected,
      );
    }

    let mut state = State::new();

    scene::demo(&mut state);

    case(
      &state,
      &[
        "mikage false []",
        "Tidy error types",
        "Write release notes",
        "Bench log replay",
        "Profile replay allocations",
        "Fix flaky reconnect test",
        "Port sidebar to SplitView",
        "site false []",
        "Migrate blog to markdown",
        "Fix og images",
      ],
    );

    let titled = |state: &State, title: &str| {
      state
        .model
        .threads()
        .iter()
        .find(|(_, thread)| thread.title == title)
        .map(|(id, thread)| (*id, thread.project))
        .unwrap()
    };

    let (og, site) = titled(&state, "Fix og images");

    state.model.apply(&Event::ThreadPinned { id: og }).unwrap();

    state.fold(site);

    let (main, mikage) = titled(&state, "Port sidebar to SplitView");

    state.fold(mikage);

    case(
      &state,
      &[
        "Fix og images",
        "mikage true [Idle, Unread, Working, Idle, NeedsYou]",
        "Port sidebar to SplitView",
        "site true [Stopped]",
      ],
    );

    assert_eq!(state.numbered(1), Some(main));

    state.fold(mikage);

    state.preferences.grouping = Grouping::Flat;

    assert_eq!(
      state.rows(),
      state
        .recent(Shelf::Active)
        .into_iter()
        .map(|(thread, status)| Row::Thread(thread, status))
        .collect::<Vec<Row>>(),
    );

    assert_eq!(state.preferences.collapsed_projects, BTreeSet::from([site]));

    state.scope_sidebar(Some(site));

    case(&state, &["Fix og images", "Migrate blog to markdown"]);

    let (foo, bar) = (ThreadId::generate_at(0), ThreadId::generate_at(0));

    for (id, parent, title) in [(foo, None, "foo"), (bar, Some(foo), "bar")] {
      state
        .model
        .apply(&Event::ThreadCreated {
          id,
          parent,
          pending: false,
          project: site,
          title: title.into(),
          worktree: "/foo".into(),
        })
        .unwrap();
    }

    let shelf = |state: &State, shelf| {
      state
        .recent(shelf)
        .into_iter()
        .map(|(thread, _)| state.model.threads()[&thread].title.clone())
        .collect::<Vec<String>>()
    };

    state.model.apply(&Event::ThreadClosed { id: bar }).unwrap();

    case(
      &state,
      &["Fix og images", "Migrate blog to markdown", "foo"],
    );

    assert_eq!(shelf(&state, Shelf::Settled), ["bar"]);

    state
      .model
      .apply(&Event::ThreadReopened { id: bar })
      .unwrap();

    state.model.apply(&Event::ThreadClosed { id: foo }).unwrap();

    state.preferences.grouping = Grouping::Project;

    state.fold(site);

    case(
      &state,
      &[
        "Fix og images",
        "site false []",
        "Migrate blog to markdown",
        "bar",
      ],
    );

    assert_eq!(shelf(&state, Shelf::Settled), ["foo"]);

    state
      .model
      .apply(&Event::ThreadReopened { id: foo })
      .unwrap();

    state
      .model
      .apply(&Event::ThreadSnoozed {
        id: bar,
        until: Timestamp::from(1),
      })
      .unwrap();

    assert_eq!(shelf(&state, Shelf::Snoozed), ["bar"]);
  }

  #[test]
  fn catalog() {
    let mut state = State::new();

    let harness = "foo".parse::<HarnessName>().unwrap();

    let option = |current: &str| ConfigOption {
      category: None,
      current: current.into(),
      id: "bar".into(),
      name: "baz".into(),
      values: Vec::new(),
    };

    assert_eq!(state.catalog(&harness), []);

    state
      .model
      .apply(&Event::HarnessProbed {
        harness: harness.clone(),
        probe: Probe {
          account: None,
          auth: Vec::new(),
          message: None,
          options: vec![option("foo")],
          status: ProbeStatus::Ready,
          support: None,
          version: None,
        },
      })
      .unwrap();

    assert_eq!(state.catalog(&harness), [option("foo")]);

    state.configure("bar".into(), "baz".into());

    let picker = Picker {
      rail: Rail::Harness(harness.clone()),
      ..Picker::default()
    };

    assert_eq!(
      state.browsing(&picker),
      (harness.clone(), [option("foo")].as_slice(), BTreeMap::new()),
    );

    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let session = SessionId::generate();

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "foo".into(),
        worktree: "/foo".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: harness.clone(),
        id: session,
        native: None,
        since: None,
        thread,
      },
      Event::SessionConfigured {
        id: session,
        options: vec![option("qux")],
      },
    ] {
      state.model.apply(&event).unwrap();
    }

    assert_eq!(state.catalog(&harness), [option("qux")]);
  }

  #[test]
  fn options() {
    let mut state = State::new();

    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let session = SessionId::generate();

    let option = ConfigOption {
      category: None,
      current: "foo".into(),
      id: "bar".into(),
      name: "baz".into(),
      values: Vec::new(),
    };

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "foo".into(),
        worktree: "/foo".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: state.active(),
        id: session,
        native: None,
        since: None,
        thread,
      },
      Event::SessionConfigured {
        id: session,
        options: vec![option.clone()],
      },
    ] {
      state.model.apply(&event).unwrap();
    }

    state.configure("bar".into(), "qux".into());

    assert_eq!(
      state.options(),
      (
        [option.clone()].as_slice(),
        [("bar".into(), "qux".into())].into()
      ),
    );

    let harness = state.active();

    for (project, option, value) in [
      (None, "bar", "saved"),
      (Some(project), "baz", "own"),
      (None, "qux", "kept"),
    ] {
      state
        .model
        .apply(&Event::SettingChanged {
          key: SettingKey::Option {
            harness: harness.clone(),
            option: option.into(),
          },
          scope: project.into(),
          value: Some(value.into()),
        })
        .unwrap();
    }

    state.selection = Selection::Project(project);

    state.configure("baz".into(), "picked".into());

    state.configure("qux".into(), "kept".into());

    assert_eq!(
      state.options().1,
      [
        ("bar".into(), "qux".into()),
        ("baz".into(), "picked".into()),
        ("qux".into(), "kept".into()),
      ]
      .into(),
    );

    assert_eq!(
      state.unsaved(),
      [("bar", "qux"), ("baz", "picked")].map(|(option, value)| {
        mikage_protocol::Change {
          key: SettingKey::Option {
            harness: harness.clone(),
            option: option.into(),
          },
          scope: mikage_protocol::Scope::Global,
          value: Some(value.into()),
        }
      }),
    );

    let other = "other".parse::<HarnessName>().unwrap();

    state
      .model
      .apply(&Event::SettingChanged {
        key: SettingKey::Harness,
        scope: Some(project).into(),
        value: Some(other.to_string().into()),
      })
      .unwrap();

    assert_eq!(
      (state.active(), state.options().1),
      (other, BTreeMap::new())
    );
  }
}

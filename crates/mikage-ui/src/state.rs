use super::*;

#[cfg(test)]
pub(crate) mod tests;

const CHOICES_SETTLED: &str = "This thread is settled. Un-settle it to change \
   its model, effort or permissions.";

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
  pub(crate) commit_messages: HashMap<ThreadId, TextEdit>,
  pub(crate) committing: Vec<Command>,
  pub(crate) connection: Connection,
  pub(crate) consent: Consent,
  pub(crate) context_hint: TooltipState,
  pub(crate) copied: Option<(String, i64)>,
  pub(crate) cursor: Option<ThreadId>,
  pub(crate) days: Slot<(mikage_protocol::Scope, SettingKey), TextEdit>,
  pub(crate) diff: DiffPanel,
  pub(crate) dismissed: Option<(Selection, String)>,
  pub(crate) drafts: BTreeMap<DraftKey, Draft>,
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) drafts_saved: Option<Saved<Drafts>>,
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
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) keymap_saved: Option<Saved<Keymap>>,
  pub(crate) launched: i64,
  pub(crate) link: Option<Link>,
  pub(crate) linked: Option<Linked>,
  pub(crate) machine: Option<Machine>,
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) menu: Option<(AppHandle<State>, MenuBar)>,
  pub(crate) minimap: Minimap,
  pub(crate) mode: Mode,
  pub(crate) model: mikage_protocol::State,
  outcome: Option<Outcome>,
  pub(crate) overlays: Overlays,
  pub(crate) pasted: Option<(String, i64)>,
  pub(crate) placement: Slot<ProjectId, Placement>,
  pub(crate) preferences: Preferences,
  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) preferences_saved: Option<Saved<Preferences>>,
  pub(crate) provider: Option<HarnessName>,
  pub(crate) rebind: Option<Rebind>,
  pub(crate) recalled: Option<(ThreadId, usize)>,
  pub(crate) receiver: mpsc::Receiver<Message>,
  pub(crate) releases: Option<Arc<dyn Releases>>,
  relisting: Option<ProjectId>,
  pub(crate) renaming: Option<Rename>,
  pub(crate) resizing: Option<Divider>,
  pub(crate) rewinding: HashSet<RunId>,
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
  pub(crate) title: String,
  toggled: BTreeMap<SettingKey, Vec<String>>,
  pub(crate) undo: Option<(Undo, i64)>,
  pub(crate) uninstalled: Visibility,
  pub(crate) updater: Option<Box<dyn Updater>>,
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

  const HOUR: i64 = 3_600_000;

  pub(crate) const NAME: &str = "mikage";

  const PASTED: i64 = 8_000;

  const PLAYBACK: Duration = Duration::from_millis(33);

  const SAMPLE: WakeKey = WakeKey::new(1);

  const SAMPLE_INTERVAL: i64 = 2_000;

  const SHOWN: usize = 4;

  const UPDATE: WakeKey = WakeKey::new(4);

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

  pub(crate) fn active(&self, at: Selection) -> HarnessName {
    self
      .locked(at)
      .or(self.choices().harness())
      .cloned()
      .unwrap_or_else(|| self.model.settings().harness(self.project()))
  }

  pub(crate) fn active_at(&self, thread: ThreadId) -> i64 {
    self.model.active_at(thread).unwrap_or_default()
  }

  pub(crate) fn add_mcp_server(&mut self, tx: &mut Tx) {
    self.overlays.open(Modal::Settings(Pane::Tools));

    self.open_dialog(Dialog::McpServer(McpForm::default()), tx);
  }

  pub(crate) fn add_next(&mut self) {
    let Some(adding) = self.overlays.form_mut::<AddProvider>() else {
      return;
    };

    match adding.step {
      AddStep::Config(_) => self.submit_dialog(),
      AddStep::Identity | AddStep::Provider => {
        adding.next(&self.builtins, &self.harnesses);
      }
    }
  }

  pub(crate) fn add_provider(&mut self, tx: &mut Tx) {
    self.overlays.open(Modal::Settings(Pane::Providers));

    let adding = AddProvider {
      base: self
        .builtins
        .iter()
        .find(|info| {
          info.name.to_string() == mikage_protocol::Settings::HARNESS
        })
        .or_else(|| self.builtins.first())
        .map(|info| info.name.clone()),
      ..AddProvider::default()
    };

    self.open_dialog(Dialog::AddProvider(adding), tx);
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

  pub(crate) fn advertises(&self, at: Selection, name: &str) -> bool {
    self
      .commands(at)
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

  fn answering(&self, at: Selection) -> Option<ApprovalId> {
    self
      .question(at.thread().or_else(|| self.attended())?)
      .filter(|(_, approval)| approval.input && self.editing(at).is_none())
      .map(|(id, _)| id)
  }

  pub(crate) fn approval(&self) -> Option<ApprovalId> {
    self
      .pending(self.attended()?)
      .filter(|(_, approval)| !Self::asks(approval))
      .map(|(id, _)| id)
  }

  fn arrive(&mut self, selection: Selection) -> Result<(), String> {
    if let Selection::Thread(thread) = selection
      && !selection.exists(&self.model)
    {
      return Err(format!("mikage has no thread `{thread}`"));
    }

    self.overlays.clear();
    self.thumbnails.release();
    self.select(selection);

    Ok(())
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
    at: Selection,
    attachments: impl IntoIterator<Item = Attachment>,
  ) {
    let staged = &mut self.draft_in_mut(at).attachments;

    for attachment in attachments {
      if !staged.contains(&attachment) {
        staged.push(attachment);
      }
    }
  }

  pub(crate) fn attach_paths(&mut self, at: Selection, paths: &[PathBuf]) {
    for attachment in paths
      .iter()
      .filter_map(|path| path.to_str()?.parse::<Attachment>().ok())
    {
      #[cfg(not(target_arch = "wasm32"))]
      let attachment = self.shrink(at, attachment);

      self.take(at, attachment);
    }
  }

  fn attached(&mut self, result: FileDialogFilesResult) {
    match result {
      Ok(Some(paths)) => self.attach_paths(self.selection, &paths),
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
      self.run(Command::OpenScratch);
    }
  }

  pub(crate) fn beside(&self, at: Selection) -> bool {
    self.side_chat().map(Selection::Thread) == Some(at)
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
          self.visit(Command::OpenProject { root });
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
      && let Err(error) = self.gallery.add(&path)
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

    if tab == self.active(picker.at) {
      let (options, config) = self.options(picker.at);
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
    if let Some(outcome) = self.send_bulk(bulk, threads, until) {
      self.outcome = Some(outcome);
    }
  }

  pub(crate) fn busy(&self) -> usize {
    self
      .model
      .threads()
      .keys()
      .filter(|thread| self.running(**thread).is_some())
      .count()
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

  pub(crate) fn cancel_edit(&mut self, thread: ThreadId) -> bool {
    let Some(edit) = self
      .edited(thread)
      .and_then(|run| self.drafts.remove(&DraftKey::Queued(run)))
    else {
      return false;
    };

    self.draft_in_mut(Selection::Thread(thread)).text.focused |=
      edit.text.focused;

    true
  }

  pub(crate) fn cancel_update(&mut self, tx: &mut Tx) {
    if let Some(updater) = &mut self.updater {
      updater.cancel();
    }

    self.updated(tx);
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

    self.preferences.update_due = Some(now + Self::HOUR);

    if let Updates::Refused(_) = self.updates
      && let Some(updater) = &mut self.updater
    {
      updater.cancel();
    }

    if !self.updates.installing() {
      self.updates = Updates::Checking;
    }

    releases.latest(self.outbox());
  }

  fn choices(&self) -> &Choices {
    if self.selection == Selection::Automations {
      &self.automation_draft.choices
    } else {
      &self.choices
    }
  }

  pub(crate) fn choices_blocked(&self, at: Selection) -> Option<&'static str> {
    at.thread()
      .and_then(|thread| self.model.threads().get(&thread))
      .is_some_and(|thread| !thread.is_open())
      .then_some(CHOICES_SETTLED)
  }

  fn choices_mut(&mut self) -> &mut Choices {
    if self.selection == Selection::Automations {
      &mut self.automation_draft.choices
    } else {
      &mut self.choices
    }
  }

  pub(crate) fn choose(&mut self, entry: Entry, tx: &mut Tx) {
    if let Entry::Action(action) = entry
      && action.blocked(self).is_some()
    {
      return;
    }

    let palette = self.overlays.palette.take();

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
      Entry::Setting(pane) => self.overlays.open(Modal::Settings(pane)),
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
      BranchChoice::Create(branch) => branch
        .parse()
        .map(|branch| Command::CreateBranch { branch, thread }),
      BranchChoice::Current(_) => {
        self.overlays.popover = None;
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
      BranchChoice::Switch(branch) => branch
        .parse()
        .map(|branch| Command::SwitchBranch { branch, thread }),
    };

    let command = match command {
      Ok(command) => command,
      Err(error) => {
        if let Some(picker) = self.branch_picker_mut() {
          picker.phase = FormPhase::Refused(error.to_string());
        }

        return;
      }
    };

    if self.switch_blocked(thread).is_none()
      && self.run(command.clone())
      && let Some(picker) = self.branch_picker_mut()
    {
      picker.phase = FormPhase::Sent(command.clone().into());

      if picker.intent == BranchIntent::Commit {
        self.committing.push(command);
      }
    }
  }

  pub(crate) fn choose_location(tx: &mut Tx) {
    tx.open_folder(FileDialogOptions::default(), |s: &mut State, result, _| {
      match result {
        Ok(Some(path)) => {
          if let Ok(path) = Utf8PathBuf::try_from(path)
            && let Some(form) = s.overlays.form_mut::<AddProject>()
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
    at: Selection,
    harness: HarnessName,
    option: String,
    value: String,
  ) -> bool {
    if self.refuses_choices(at) {
      return false;
    }

    if self.locked(at).is_none() && self.active(at) != harness {
      self.choices_mut().choose(harness);
    }

    self.configure(at, option, value)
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

  pub(crate) fn clearable(&self, at: Selection) -> bool {
    let started = at
      .thread()
      .is_some_and(|thread| !self.model.conversation(thread).is_empty());

    started && self.answering(at).is_none() && self.editing(at).is_none()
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
    self.overlays.popover = None;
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
      self.overlays.dialog =
        Some(Dialog::Confirm(Confirm::CloseTerminal { id, thread }));
      return None;
    }

    self.end_terminal(id)
  }

  pub(crate) fn close_top(&mut self) {
    self.overlays.close_top();
    self.thumbnails.release();
  }

  pub(crate) fn commands(&self, at: Selection) -> Option<&[SlashCommand]> {
    let thread = at.thread();

    let harness = self.active(at);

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
      self.overlays.dialog = Some(Dialog::Confirm(Confirm::Commit {
        branch,
        publish,
        thread,
      }));

      return;
    }

    let branch = branch.filter(|_| self.model.in_checkout(thread));

    self.send_commit(branch, publish, thread);
  }

  pub(crate) fn commit_dialog(&self) -> Option<&CommitDialog> {
    let Some(Dialog::Commit(dialog)) = &self.overlays.dialog else {
      return None;
    };

    Some(dialog)
  }

  fn commit_dialog_of(
    &mut self,
    thread: ThreadId,
  ) -> Option<&mut CommitDialog> {
    self
      .overlays
      .form_mut::<CommitDialog>()
      .filter(|dialog| dialog.thread == thread)
  }

  pub(crate) fn commit_rename(&mut self) {
    let Some(mut rename) = self.renaming.take() else {
      return;
    };

    if rename.title.text.trim().is_empty() {
      self.error = Some(UNTITLED.into());
      return;
    }

    if self.submit_form(&mut rename) != Settled::Close {
      self.renaming = Some(rename);
    }
  }

  pub(crate) fn compare(&mut self, options: DiffOptions) {
    self.diff.options = options;

    self.refresh();
  }

  pub(crate) fn complete(
    &mut self,
    at: Selection,
    index: usize,
    tx: &mut Tx,
  ) -> bool {
    let text = &self.draft_in(at).text.text;

    let completed = match self
      .completions(at)
      .and_then(|completions| completions.get(index).copied())
    {
      Some(Completion::Builtin(builtin)) if !builtin.waits() => {
        tx.focus(self.field(at), false);
        builtin.run(at, "", self, tx);
        return true;
      }
      Some(completion @ (Completion::Builtin(_) | Completion::Command(_))) => {
        format!("/{} ", completion.name())
      }
      Some(Completion::File(path)) => {
        let query = self.mention(at).map_or(0, str::len);
        format!("{}@{path} ", &text[..text.len() - query - 1])
      }
      None => return false,
    };

    self.draft_in_mut(at).text = TextEdit::new(completed);
    self.slash = Highlight::default();

    tx.focus(self.field(at), false);

    true
  }

  pub(crate) fn completions(
    &self,
    at: Selection,
  ) -> Option<Vec<Completion<'_>>> {
    let text = self.draft_in(at).text.text.as_str();

    let dismissed = self
      .dismissed
      .as_ref()
      .is_some_and(|(held, dismissed)| *held == at && dismissed == text);

    if at == Selection::Automations || dismissed {
      return None;
    }

    if let Some(query) = self.mention(at) {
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

    let query = text.strip_prefix('/')?;

    if query.contains(char::is_whitespace) {
      return None;
    }

    let commands = self.commands(at).unwrap_or_default();

    let fold = rune_kit::search::Fold::default();

    let mut completions = Builtin::ALL
      .into_iter()
      .filter(|builtin| builtin.available(at, self))
      .map(Completion::Builtin)
      .chain(
        commands
          .iter()
          .filter(|command| !Builtin::hides(at, command, self))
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
    self.draft_in(self.selection)
  }

  pub(crate) fn composed_mut(&mut self) -> &mut Draft {
    self.draft_in_mut(self.selection)
  }

  pub(crate) fn configure(
    &mut self,
    at: Selection,
    option: String,
    value: String,
  ) -> bool {
    let Some(thread) = at.thread() else {
      let harness = self.active(at);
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
    self.overlays.dialog = None;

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
      } => self.send_commit(Some(branch), publish, thread),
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
        self.run_on(Some(branch), |branch| Command::Push { branch, thread });
      }
      Confirm::RemoveProject(project) => {
        self.run(Command::RemoveProject {
          force: true,
          project,
        });
      }
      Confirm::Restart => self.relaunch(tx),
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
      Link::Thread(thread) => Ok(Selection::Thread(*thread)),
    };

    match selection.and_then(|selection| self.arrive(selection)) {
      Ok(()) => {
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

  pub(crate) fn detach(&mut self, at: Selection, attachment: &Attachment) {
    self
      .draft_in_mut(at)
      .attachments
      .retain(|candidate| candidate != attachment);
  }

  pub(crate) fn detailed(&self, frame: Frame) -> bool {
    self
      .thread()
      .is_some_and(|thread| self.model.threads().contains_key(&thread))
      && self.preferences.details == Visibility::Shown
      && self.details_fit(frame)
  }

  pub(crate) fn details_fit(&self, frame: Frame) -> bool {
    let Frame::Wide { width } = frame else {
      return false;
    };

    !self.maximized() && self.room(width) >= details::ROOM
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

  pub(crate) fn download(&mut self, tx: &mut Tx) {
    if let Some(version) = self.update()
      && let Some(updater) = &mut self.updater
    {
      updater.download(version);
    }

    self.updated(tx);
  }

  pub(crate) fn draft_in(&self, at: Selection) -> &Draft {
    self
      .drafts
      .get(&self.draft_key(at))
      .unwrap_or_else(|| Draft::empty())
  }

  pub(crate) fn draft_in_mut(&mut self, at: Selection) -> &mut Draft {
    self.drafts.entry(self.draft_key(at)).or_default()
  }

  fn draft_key(&self, at: Selection) -> DraftKey {
    match at {
      Selection::Automations => DraftKey::Automation,
      Selection::Inbox => self
        .cursor
        .and_then(|thread| self.question(thread))
        .map_or(DraftKey::Hero, |(question, _)| DraftKey::Answer(question)),
      Selection::None | Selection::Project(_) => DraftKey::Hero,
      Selection::Thread(thread) => self
        .edited(thread)
        .map_or(DraftKey::Thread(thread), DraftKey::Queued),
    }
  }

  pub(crate) fn drafted(&self, key: DraftKey) -> bool {
    key != self.draft_key(self.selection)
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
        self.visit(Command::OpenProject { root });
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
        .update_due
        .is_none_or(|due| !(1..=Self::DAY).contains(&(due - now)))
  }

  pub(crate) fn edit(&mut self, run: RunId) {
    match self.model.rewindable(run) {
      Ok(()) => self.overlays.dialog = Some(Dialog::Rewind(run)),
      Err(error) => self.error = Some(Self::refusal(&error)),
    }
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
    if self.editing(self.selection).is_some() {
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

  pub(crate) fn edit_mcp_server(&mut self, server: &McpName, tx: &mut Tx) {
    let servers = self.model.settings().mcp_servers();

    if let Some(info) = servers.iter().find(|info| info.name == *server) {
      self.open_dialog(Dialog::McpServer(McpForm::edit(info)), tx);
    }
  }

  pub(crate) fn edit_queued(&mut self, run: RunId) {
    let Some(data) = self.model.runs().get(&run) else {
      return;
    };

    let thread = data.thread;

    if self.edited(thread) == Some(run) {
      return;
    }

    let draft = Draft::from(Prompt {
      attachments: data.attachments.clone(),
      fresh: false,
      text: data.prompt.clone(),
    });

    self.cancel_edit(thread);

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

  pub(crate) fn editing(&self, at: Selection) -> Option<RunId> {
    at.thread().and_then(|thread| self.edited(thread))
  }

  pub(crate) fn editor(&self) -> Option<Editor> {
    self
      .editors
      .iter()
      .find(|editor| self.preferences.editor.as_deref() == Some(editor.name()))
      .or(self.editors.first())
      .copied()
  }

  pub(crate) fn empty_text(&mut self, at: Selection) {
    let draft = self.draft_in_mut(at);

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
    let Some(palette) = &self.overlays.palette else {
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
        return SnoozeChoice::local(self.clock.now())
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

  pub(crate) fn failed(&self, thread: ThreadId) -> Option<RunId> {
    self
      .model
      .last_run(thread)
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

  pub(crate) fn field(&self, at: Selection) -> &'static str {
    if self.beside(at) {
      side_chat::FIELD
    } else if at == Selection::Automations {
      "automation-request"
    } else {
      "composer"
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

    self.drafts_unsaved = None;

    if let Some(saved) = &mut self.drafts_saved
      && let Err(error) = saved.save(&current)
    {
      self.error = Some(error.to_string());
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

  pub(crate) fn follow_up(&self, at: Selection, alternate: bool) -> FollowUp {
    if self.fresh(at) {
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

  fn forget(&mut self) {
    let model = &self.model;

    let approval = |id: &ApprovalId| model.approvals().contains_key(id);

    let project = |id: &ProjectId| model.projects().contains_key(id);

    let run = |id: &RunId| model.runs().contains_key(id);

    let thread = |id: &ThreadId| model.threads().contains_key(id);

    self.asked.retain(|id, _| approval(id));
    self.branches.retain(|id, _| project(id));
    self.cloned.retain(project);
    self.commit_messages.retain(|id, _| thread(id));
    self.drawers.retain(|id, _| thread(id));
    self.ending.retain(|id| model.sessions().contains_key(id));
    self.files.retain(|(id, checkout), _| {
      project(id) && checkout.as_ref().is_none_or(thread)
    });
    self.history.forget(|selection| selection.exists(model));
    self.rewinding.retain(run);
    self.sides.retain(|id, side| thread(id) && thread(side));
    self.skipped.retain(run);
    self.stopping.retain(|id, _| run(id));
    self.streams.retain(|id, _| run(id));
    self.tails.retain(|id, _| thread(id));
    self.viewing.retain(run);

    if self.connection.remote().is_none() {
      return;
    }

    self.drafts.retain(|key, _| match key {
      DraftKey::Answer(id) => approval(id),
      DraftKey::Automation | DraftKey::Hero => true,
      DraftKey::Queued(id) => run(id),
      DraftKey::Thread(id) => thread(id),
    });
    self.preferences.collapsed_projects.retain(project);
    self.preferences.scopes.retain(|id, _| thread(id));
  }

  pub(crate) fn fork(&mut self, thread: ThreadId, run: Option<RunId>) -> bool {
    self.visit(Command::ForkThread {
      maker: None,
      run,
      thread,
    })
  }

  pub(crate) fn fresh(&self, at: Selection) -> bool {
    self.draft_in(at).fresh && self.clearable(at)
  }

  pub(crate) fn freshen(&mut self, at: Selection) {
    self.draft_in_mut(at).fresh = true;

    self.empty_text(at);
  }

  pub(crate) fn front(&self) -> Layer {
    if let Some(layer) = self
      .overlays
      .front(self.frame.sheet(), |host| self.hosts(host))
    {
      return layer;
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
        Selection::Thread(_) => {
          !self.maximized() && self.choices_blocked(self.selection).is_none()
        }
      },
      Host::Details => self.details_shown(),
      Host::Hero => self.hero().is_some(),
      Host::Picker(at) if self.beside(at) => self.choices_blocked(at).is_none(),
      Host::Picker(at) => at == self.selection && self.hosts(Host::Composer),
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
    if self.mode != Mode::Scene {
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

  fn list_branches(&mut self, project: ProjectId) -> bool {
    let listed = self.run(Command::Branches {
      project,
      thread: None,
    });

    let listing = if listed {
      Listing::Loading
    } else {
      Listing::Failed
    };

    self.branches.insert(project, listing);

    listed
  }

  pub(crate) fn list_changes(&mut self) {
    let Some(dialog) = self.overlays.form_mut::<CommitDialog>() else {
      return;
    };

    dialog.files = Listing::Loading;

    let thread = dialog.thread;

    let listed = self.run(Command::Diff {
      options: CommitDialog::options(),
      thread,
    });

    if !listed && let Some(dialog) = self.overlays.form_mut::<CommitDialog>() {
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

  pub(crate) fn listed(&self, at: Selection) -> Vec<&HarnessName> {
    let active = self.active(at);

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

  #[cfg(not(target_arch = "wasm32"))]
  fn load<T: Clone + ConfigFile + PartialEq>(
    &mut self,
    path: Utf8PathBuf,
    base: T,
  ) -> (T, Option<Saved<T>>) {
    match Saved::load(path, &base) {
      Ok(saved) => (saved.value().clone(), self.mode.saves().then_some(saved)),
      Err(error) => {
        self.error = Some(
          self
            .error
            .take()
            .into_iter()
            .chain([format!("{error}; {} will not be saved", T::NAME)])
            .collect::<Vec<String>>()
            .join("\n"),
        );

        (base, None)
      }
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

  pub(crate) fn locked(&self, at: Selection) -> Option<&HarnessName> {
    at.thread()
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
          .messages()
          .map(str::trim)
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

  pub(crate) fn measure_terminals(&mut self, cell: f32) {
    for drawer in self.drawers.values_mut() {
      drawer.measure(cell);
    }
  }

  pub(crate) fn mention(&self, at: Selection) -> Option<&str> {
    let text = &self.draft_in(at).text.text;

    if self.beside(at) || text.ends_with(char::is_whitespace) {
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
      .listed(picker.at)
      .into_iter()
      .filter(|harness| match self.locked(picker.at) {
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

    let selected = self.selected(picker.at);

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
      commit_messages: HashMap::new(),
      committing: Vec::new(),
      connection: Connection::Pending,
      consent: Consent::Unasked,
      context_hint: TooltipState::tooltip().open_delay(0.5).interactive(false),
      copied: None,
      cursor: None,
      days: Slot::default(),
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
      #[cfg(not(target_arch = "wasm32"))]
      keymap_saved: None,
      launched: 0,
      link: None,
      linked: None,
      machine: None,
      #[cfg(not(target_arch = "wasm32"))]
      menu: None,
      minimap: Minimap::default(),
      mode: Mode::Live,
      harnesses: Vec::new(),
      history: History::default(),
      hold: Hold::default(),
      model: mikage_protocol::State::default(),
      outcome: None,
      overlays: Overlays::default(),
      pasted: None,
      placement: Slot::default(),
      preferences: Preferences::default(),
      #[cfg(not(target_arch = "wasm32"))]
      preferences_saved: None,
      provider: None,
      rebind: None,
      recalled: None,
      receiver,
      releases: None,
      relisting: None,
      renaming: None,
      resizing: None,
      rewinding: HashSet::new(),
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
      title: Self::NAME.into(),
      toggled: BTreeMap::new(),
      undo: None,
      uninstalled: Visibility::Hidden,
      updater: None,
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
        self.visit(Command::OpenAutomation { automation: id });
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

    self.overlays.popover = Some(Popover::Branches(picker));

    tx.focus_when_shown(BranchPicker::FIELD, false);
  }

  pub(crate) fn open_comment(
    &mut self,
    thread: ThreadId,
    id: ReviewCommentId,
    tx: &mut Tx,
  ) {
    if self.side_chat() == Some(thread) {
      self.select(Selection::Thread(thread));
    }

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

    self.overlays.popover = None;

    let dialog = CommitDialog {
      message: self.commit_messages.remove(&thread).unwrap_or_default(),
      ..CommitDialog::new(branch, thread)
    };

    self.open_dialog(Dialog::Commit(dialog), tx);

    self.list_changes();
  }

  pub(crate) fn open_dialog(&mut self, dialog: Dialog, tx: &mut Tx) {
    if let Some(field) = dialog.focus() {
      tx.focus_when_shown(field, false);
    }

    self.overlays.dialog = Some(dialog);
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

  pub(crate) fn open_notified(&mut self, thread: ThreadId) {
    if let Err(error) = self.arrive(Selection::Thread(thread)) {
      self.error = Some(error);
    }
  }

  pub(crate) fn open_palette(&mut self, page: Option<Page>, tx: &mut Tx) {
    self.overlays.palette = Some(CommandPalette {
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
    self.overlays.popover = Some(popover);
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
    self.overlays.open(Modal::Viewer(Viewer::new(
      items,
      index,
      self.waker.as_ref(),
    )));
  }

  pub(crate) fn options(
    &self,
    at: Selection,
  ) -> (&[ConfigOption], BTreeMap<String, String>) {
    let thread = at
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
      None => self.catalog(&self.active(at)),
    };

    let config = if let Some((_, thread)) = thread {
      thread.config.clone()
    } else {
      let harness = self.active(at);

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
    if self.composable() && self.paste_file(self.selection, content) {
      return true;
    }

    self.compose(content.text())
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn paste_file(
    &mut self,
    at: Selection,
    content: &ClipboardContent,
  ) -> bool {
    if self.answering(at).is_some() {
      return false;
    }

    let (name, contents, notice) = match Pasted::new(content) {
      Pasted::Files(paths) => {
        self.attach_paths(at, paths);
        return true;
      }
      Pasted::Image(image) => (Pasted::IMAGE, image.png(), None),
      Pasted::Inline => return false,
      Pasted::LargeText(text) => (
        PastedText::FILE,
        text.0.as_bytes(),
        Some((text.notice(), self.clock.now())),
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
        if self.take(at, attachment) {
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
    if self.resizing.is_some() {
      return;
    }

    if let Some(saved) = &mut self.preferences_saved
      && let Err(error) = saved.save(&self.preferences)
    {
      self.error = Some(error.to_string());
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn persist_drafts(&mut self, now: i64) -> bool {
    let Some(saved) = &self.drafts_saved else {
      return false;
    };

    let current = Drafts::of(self);

    if *saved.value() == current {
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

    self.flush_drafts();

    false
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn persist_keymap(&mut self) {
    if let Some(saved) = &mut self.keymap_saved
      && let Err(error) = saved.save(&self.keymap)
    {
      self.error = Some(error.to_string());
    }
  }

  pub(crate) fn pick(&mut self, thread: ThreadId, index: usize) -> bool {
    let Some((id, option)) =
      self.question(thread).and_then(|(id, approval)| {
        Some((id, approval.options.get(index)?.id.clone()))
      })
    else {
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
    let now = self.clock.now();

    let mut changed = self.hint(TooltipEvent::Tick { now: clock }, tx);

    self.settle_find();

    self.settle_popover();

    let hold = self.hold.tick(clock);

    changed |= hold != self.hold;

    self.hold = hold;

    changed |= self.updated(tx);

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

      let hero = if let Message::Visited {
        result: Ok(Response::ProjectOpened { project }),
        ..
      } = message
      {
        Some(Selection::Project(project))
      } else {
        None
      };

      let rename = matches!(
        message,
        Message::Reply {
          command: Command::RenameThread { .. },
          result: Err(_),
        },
      );

      self.receive(message, now);

      if rename
        && !tx.text_focused()
        && let Some(Rename { place, thread, .. }) = self.renaming
      {
        self.rename(thread, place, tx);
      }

      if hero == Some(self.selection) {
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

    self.settle_batch();

    self.settle_dialog();

    self.settle_rename();

    if self.overlays.modal() != Some(&Modal::Settings(Pane::Keybindings)) {
      self.rebind = None;
    }

    if self.due(now) {
      self.check(now);
    }

    if let Some(due) = self.preferences.update_due
      && let Ok(wait) = u64::try_from(due - now)
    {
      tx.wake_after_key(Self::UPDATE, Duration::from_millis(wait));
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

    let listing = self.mention(self.selection).is_some()
      || self
        .overlays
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
    })) = self.overlays.modal()
      && (player.is_playing() || player.is_seeking())
    {
      tx.wake_after(Self::PLAYBACK);
      changed = true;
    }

    changed
  }

  pub(crate) fn popover(&self) -> Option<&Popover> {
    self
      .overlays
      .popover
      .as_ref()
      .filter(|popover| self.hosts(popover.host()))
  }

  fn popover_mut(&mut self) -> Option<&mut Popover> {
    let hosted = self.popover().is_some();

    self.overlays.popover.as_mut().filter(|_| hosted)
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
      self.overlays.dialog =
        Some(Dialog::Confirm(Confirm::Push { branch, thread }));

      return;
    }

    let branch = branch.filter(|_| self.model.in_checkout(thread));

    self.run_on(branch, |branch| Command::Push { branch, thread });
  }

  pub(crate) fn question(
    &self,
    thread: ThreadId,
  ) -> Option<(ApprovalId, &Approval)> {
    self
      .pending(thread)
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

    if let Some(updater) = &mut self.updater {
      updater.quit();
    }
  }

  pub(crate) fn quote(&mut self, thread: ThreadId, text: &str) {
    let quote = text
      .trim()
      .lines()
      .map(|line| format!("> {line}").trim_end().to_owned())
      .collect::<Vec<String>>()
      .join("\n");

    let draft = &mut self.draft_in_mut(Selection::Thread(thread)).text;

    *draft = TextEdit::new(format!("{quote}\n\n{}", draft.text.trim()));
  }

  pub(crate) fn reaches(&self, area: Area) -> bool {
    match self.front() {
      Layer::Dialog | Layer::Palette => false,
      Layer::Modal => match self.overlays.modal() {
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

        self.settle_edits();

        self.forget();

        self.view();

        if self.preferences.inspector == Visibility::Shown {
          self.refresh();
        }

        self.deliver_link();
      }
      Message::Created { draft, thread } => {
        if self.draft_key(self.selection) == draft {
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
      Message::Latest(latest) => {
        if let Some(latest) = latest {
          self.preferences.latest_release = Some(latest);
          self.preferences.update_due = Some(now + Self::DAY);
        }

        if !self.updates.installing() {
          self.updates = if latest.is_some() {
            Updates::Checked
          } else {
            Updates::Failed
          };
        }
      }
      Message::Mismatch(skew) => self.disconnected(skew.into()),
      Message::Notification(Notification::Event(record)) => {
        let at = record
          .at
          .or_else(|| self.connection.remote().map(|_| Timestamp::from(now)));

        self.record(&record.event, at, now);

        let deleted = match record.event {
          Event::ThreadDeleted { id } => self
            .model
            .threads()
            .get(&id)
            .map(|thread| (id, thread.project)),
          _ => None,
        };

        if let Err(error) = self.model.apply_at(&record.event, at) {
          self.error = Some(error.to_string());
        }

        if let Event::WorktreeAdded { thread, .. }
        | Event::WorktreeCancelled { thread }
        | Event::WorktreeFailed { thread, .. }
        | Event::WorktreeSetup { thread, .. } = record.event
        {
          self.tails.remove(&thread);
        }

        if let Event::SettingChanged { key, value, .. } = &record.event {
          self.list_harnesses();
          self.settle_toggle(key, value.as_ref());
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
          self.forget();
        }

        self.settle_dialog();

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
      Message::Visited {
        command,
        from,
        result,
      } => {
        let opened = result.as_ref().ok().and_then(Selection::opened);

        self.reply(command, result);

        if self.remains(from)
          && let Some(opened) = opened
        {
          self.select(opened);
        }
      }
    }
  }

  pub(crate) fn recent(&self, section: Shelf) -> Vec<(ThreadId, Status)> {
    self
      .roots(section)
      .into_iter()
      .flat_map(|root| self.lineage(root))
      .collect()
  }

  fn record(&mut self, event: &Event, at: Option<Timestamp>, now: i64) {
    if let Some(id) = event.ends_run() {
      self.stopping.remove(&id);
      self.streams.remove(&id);
    }

    if let Event::SessionEnded { id } = event {
      self.ending.remove(id);
    }

    if let Event::ThreadRewound { run, thread } = event
      && self.rewinding.remove(run)
      && let Some(data) = self.model.runs().get(run)
    {
      let prompt = Prompt {
        attachments: data.attachments.clone(),
        fresh: data.fresh,
        text: data.prompt.clone(),
      };

      self.give_back(DraftKey::Thread(*thread), Draft::from(prompt));
    }

    if let Event::HarnessProbed { probe, .. } = event
      && probe.status != ProbeStatus::Checking
      && let Some(at) = at
    {
      self.checked = Some(at.into());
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

  pub(crate) fn refusal(error: &StateError) -> String {
    match error {
      StateError::CommitPending { .. }
      | StateError::SwitchCommitting { .. } => "Git action in progress.".into(),
      StateError::ThreadClosed { .. } => "Un-settle the thread first.".into(),
      StateError::ThreadRunning { .. } => REWIND_BUSY.into(),
      error => error.to_string(),
    }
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

        if self.relisting.take_if(|asked| *asked == project).is_some() {
          self.error = Some(error);
        }
      }
      Command::Cancel { run } | Command::Stop { run } => {
        self.stopping.remove(&run);
        self.error = Some(error);
      }
      Command::ConfigureSettings { changes } => {
        for change in changes {
          self.settle_toggle(&change.key, change.value.as_ref());
        }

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

        let key = if self.draft_key(self.selection) == answer {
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
      Command::Rewind { run, .. } => {
        self.rewinding.remove(&run);
        self.error = Some(error);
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
      Command::ArchiveThread { .. }
      | Command::CancelClone { .. }
      | Command::CancelWorktree { .. }
      | Command::Cleanup
      | Command::CloneProject { .. }
      | Command::CloseThread { .. }
      | Command::Commit { .. }
      | Command::Configure { .. }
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
      | Command::PinThread { .. }
      | Command::Probe { .. }
      | Command::Pull { .. }
      | Command::Push { .. }
      | Command::RemoveProject { .. }
      | Command::RenameThread { .. }
      | Command::ReopenThread { .. }
      | Command::Resolve { .. }
      | Command::Resume { .. }
      | Command::ResumeLimited { .. }
      | Command::RunAutomation { .. }
      | Command::MarkUnread { .. }
      | Command::MoveRun { .. }
      | Command::SignIn { .. }
      | Command::SnoozeThread { .. }
      | Command::SteerRun { .. }
      | Command::SwitchBranch { .. }
      | Command::UpdateAutomation { .. }
      | Command::ViewThread { .. } => self.error = Some(error),
    }
  }

  fn refuses_choices(&mut self, at: Selection) -> bool {
    let blocked = self.choices_blocked(at);

    if let Some(reason) = blocked {
      self.error = Some(reason.into());
    }

    blocked.is_some()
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

  fn relaunch(&mut self, tx: &mut Tx) {
    if let Some(updater) = &mut self.updater {
      updater.restart();
    }

    self.updated(tx);
  }

  pub(crate) fn relist_branches(&mut self, project: ProjectId) {
    if self.list_branches(project) {
      self.relisting = Some(project);
    }
  }

  fn remains(&self, from: Selection) -> bool {
    self.selection == from
      && self
        .overlays
        .dialog
        .as_ref()
        .is_none_or(|dialog| !dialog.typed())
  }

  pub(crate) fn removable(&self, project: ProjectId) -> bool {
    self.model.projects().contains_key(&project)
      && !self
        .model
        .threads_of(project)
        .any(|(id, _)| self.model.running(id).is_some())
  }

  pub(crate) fn remove_comment(
    &mut self,
    thread: ThreadId,
    id: ReviewCommentId,
  ) {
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

    if self.selection == Selection::Project(project) {
      self.select(Selection::None);
    }
  }

  pub(crate) fn rename(&mut self, thread: ThreadId, place: Place, tx: &mut Tx) {
    let Some(saved) = self.model.threads().get(&thread) else {
      return;
    };

    let title = self.renaming(thread, place).cloned().unwrap_or_else(|| {
      let mut title = TextEdit::new(saved.title.clone());

      title.set_selection(0, saved.title.len());

      title
    });

    let back = tx
      .focused()
      .filter(|key| *key != "rename")
      .map(|key| (key.to_owned(), tx.focus_visible()));

    self.renaming = Some(Rename {
      back,
      phase: FormPhase::Editing,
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
      .filter(|rename| {
        rename.phase.editable()
          && rename.thread == thread
          && rename.place == place
      })
      .map(|rename| &rename.title)
  }

  pub(crate) fn replace_draft(&mut self) {
    if let Some(Linked::Waiting(prompt)) = self.linked.take() {
      self.drafts.remove(&self.draft_key(self.selection));

      self.place_prompt(prompt);
    }
  }

  fn reply(&mut self, command: Command, result: Result<Response, String>) {
    let report = self.outcome.as_mut().and_then(|outcome| {
      outcome
        .settle(&command, result.as_ref().err().map(String::as_str))
        .then(|| outcome.report())
    });

    self.outcome.take_if(|outcome| outcome.finished());

    let owed = self
      .committing
      .iter()
      .position(|owed| *owed == command)
      .map(|index| self.committing.swap_remove(index));

    let settled =
      self.settle(&command, result.as_ref().err().map(String::as_str));

    let response = match result {
      Err(error) => {
        if let Command::ArchiveThread { thread, .. }
        | Command::PinThread { thread, .. }
        | Command::SnoozeThread { thread, .. } = &command
        {
          self.undo = self
            .undo
            .take()
            .and_then(|(undo, at)| Some((undo.without(*thread)?, at)));
        }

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

    if let Some(Command::CreateBranch { branch, thread }) = owed {
      self.run(Command::Commit {
        branch: Some(branch),
        files: None,
        message: None,
        publish: Publish::Commit,
        thread,
      });
    }

    match response {
      Response::AutomationCreated { .. }
      | Response::AutomationOpened { .. }
      | Response::AutomationTriggered { .. }
      | Response::CleanupStarted { .. }
      | Response::CloneStarted { .. }
      | Response::Delegated { .. }
      | Response::Harnesses { .. }
      | Response::ProjectOpened { .. }
      | Response::RunQueued { .. } => {}
      Response::Branches {
        branches,
        current,
        default,
        occupied,
      } => {
        let Command::Branches { project, thread } = command else {
          return;
        };

        let listing = Listing::Ready(Branches {
          current,
          default,
          names: branches,
          occupied,
        });

        if let Some(thread) = thread {
          if let Some(picker) = self.branch_picker_of(thread) {
            picker.listing = listing;
          }
        } else {
          self.relisting.take_if(|asked| *asked == project);
          self.branches.insert(project, listing);
        }
      }
      Response::Diff { files } => {
        if let Command::Diff { options, thread } = command {
          self.load_changes(thread, &options, Some(&files));
          self.diff.load(thread, &options, Ok(&files));
          self.settle_review();
        }
      }
      Response::Done => {
        if let Command::Commit { thread, .. } = command {
          self.commit_messages.remove(&thread);
        } else if let Command::CreateBranch { thread, .. }
        | Command::SwitchBranch { thread, .. } = command
          && let Some(thread) = self.model.threads().get(&thread)
        {
          self.branches.remove(&thread.project);
        }
      }
      Response::File { contents, size } => {
        if let Command::ReadFile { path, thread } = command {
          if self.file.shows(thread, &path) {
            self.file.load(contents, size);
          }

          self.settle_review();
        }
      }
      Response::Files { files } => {
        if let Command::Files { project, thread } = command {
          self.files.insert((project, thread), Listing::Ready(files));
        }
      }
      Response::Machine { machine } => self.machine = Some(machine),
      Response::ThreadCreated { thread: side } => {
        if let Command::StartSideChat { thread, .. } = command
          && self.model.threads().contains_key(&thread)
        {
          self.sides.insert(thread, side);
          self.view();
        }
      }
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

  pub(crate) fn restart(&mut self, tx: &mut Tx) {
    if self.busy() == 0 {
      self.relaunch(tx);
    } else {
      self.overlays.dialog = Some(Dialog::Confirm(Confirm::Restart));
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn restore(&mut self, path: Utf8PathBuf) {
    let themes = path.with_file_name("themes");

    let preferences = self.preferences.clone();

    (self.preferences, self.preferences_saved) = self.load(path, preferences);

    self.diff.configure(&self.preferences);

    self.file.configure(&self.preferences);

    if let Err(error) = self.gallery.load(&themes, self.mode) {
      self.error.get_or_insert(error.to_string());
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn restore_drafts(&mut self, path: Utf8PathBuf) {
    let (drafts, saved) = self.load(path, Drafts::of(self));

    drafts.apply(self);

    self.drafts_saved = saved;
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn restore_keymap(&mut self, path: Utf8PathBuf) {
    (self.keymap, self.keymap_saved) = self.load(path, Keymap::default());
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

  pub(crate) fn retry(&mut self, thread: ThreadId, run: RunId) {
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

    self.send_to(thread, prompt, false);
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
    self.overlays.dialog = None;

    if self.run(Command::Rewind { files, run }) {
      self.rewinding.insert(run);
      tx.focus("composer", false);
    }
  }

  pub(crate) fn room(&self, window: f32) -> f32 {
    if window < sidebar::NARROW {
      return window;
    }

    let sidebar = match self.preferences.sidebar {
      Visibility::Hidden => 0.0,
      Visibility::Shown => self.fit_sidebar(window) + 1.0,
    };

    let aside = if self.side_chat().is_some() || self.inspecting() {
      self.fit_inspector(window) + 1.0
    } else {
      0.0
    };

    window - sidebar - aside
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

  fn run_on(
    &mut self,
    branch: Option<String>,
    command: impl FnOnce(Option<BranchName>) -> Command,
  ) {
    match branch.map(|branch| branch.parse()).transpose() {
      Ok(branch) => {
        self.run(command(branch));
      }
      Err(error) => self.error = Some(BranchNameError::to_string(&error)),
    }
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

  pub(crate) fn save_defaults(&mut self, at: Selection) {
    let unsaved = self.unsaved(at);
    self.configure_settings(unsaved);
  }

  pub(crate) fn save_instance(&mut self) {
    let Some((harness, mut instance)) = self.instance.take() else {
      return;
    };

    if self
      .selected_provider()
      .is_some_and(|info| info.name == harness)
    {
      self.submit_form(&mut instance);
    }

    self.instance.set(harness, instance);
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
    let Some(mut palette) = self.overlays.palette.take() else {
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

    self.overlays.palette = Some(palette);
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

  fn selected(&self, at: Selection) -> Option<(HarnessName, String)> {
    let (options, config) = self.options(at);

    let option = Category::Model.find(options)?;

    Some((self.active(at), option.chosen(&config).into()))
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

  pub(crate) fn send(
    &mut self,
    at: Selection,
    prompt: Prompt,
    steer: bool,
  ) -> bool {
    match at {
      Selection::Automations | Selection::None | Selection::Project(_) => {
        let (Some(_), Some(project)) =
          (self.worded(&prompt.text), self.project())
        else {
          return false;
        };

        let harness = self.active(at);

        self.request(Request::Create(NewThread {
          config: self.choices().config(&harness),
          draft: self.draft_key(at),
          harness,
          placement: self.placement(project),
          project,
          prompt,
        }))
      }
      Selection::Inbox => false,
      Selection::Thread(thread) => self.send_to(thread, prompt, steer),
    }
  }

  fn send_bulk(
    &mut self,
    bulk: Bulk,
    threads: &[ThreadId],
    until: Option<Timestamp>,
  ) -> Option<Outcome> {
    let targets = bulk.targets(self, threads, until);

    let commands = targets
      .iter()
      .map(|thread| bulk.command(*thread, until))
      .collect::<Vec<Command>>();

    if targets.is_empty()
      || !commands.iter().all(|command| self.run(command.clone()))
    {
      return None;
    }

    if let Some(undo) = bulk.undo(self, &targets) {
      self.undo = Some((undo, self.clock.now()));
    }

    if threads.iter().any(|thread| self.batch.contains(*thread)) {
      self.batch.clear();
    }

    if bulk.leaves() {
      self.leave(&targets);
    }

    Some(Outcome::new(Some(bulk), commands))
  }

  fn send_commit(
    &mut self,
    branch: Option<String>,
    publish: Publish,
    thread: ThreadId,
  ) {
    self.run_on(branch, |branch| Command::Commit {
      branch,
      files: None,
      message: None,
      publish,
      thread,
    });
  }

  fn send_to(&mut self, thread: ThreadId, prompt: Prompt, steer: bool) -> bool {
    let Some(text) = self.worded(&prompt.text) else {
      return false;
    };

    let mode = if prompt.fresh {
      SendMode::Fresh
    } else if steer {
      SendMode::Steer
    } else {
      SendMode::Queue
    };

    let data = self.model.threads().get(&thread);

    let harness = data
      .and_then(|thread| thread.harness.as_ref())
      .or(self.choices.harness())
      .cloned()
      .unwrap_or_else(|| {
        self
          .model
          .settings()
          .harness(data.map(|thread| thread.project))
      });

    self.run(Command::Send {
      attachments: prompt.attachments,
      harness: Some(harness),
      mode,
      text,
      thread,
    })
  }

  pub(crate) fn sendable(&self, at: Selection) -> bool {
    let draft = self.draft_in(at);

    if self.answering(at).is_some() || at == Selection::Automations {
      !draft.text.text.trim().is_empty()
    } else {
      draft.has_message()
    }
  }

  fn settle(&mut self, command: &Command, refusal: Option<&str>) -> Settled {
    let settled = self
      .overlays
      .dialog
      .as_mut()
      .map_or(Settled::NotMine, |dialog| dialog.settle(command, refusal));

    match settled {
      Settled::Close => {
        if let Some(dialog) = self.overlays.dialog.take() {
          dialog.accepted(self);
        }

        return settled;
      }
      Settled::NotMine => {}
      Settled::Stay => return settled,
    }

    if let Some(rename) = &mut self.renaming {
      let settled = rename.settle(command, refusal);

      match settled {
        Settled::Close => {
          self.renaming = None;
          return settled;
        }
        Settled::NotMine => {}
        Settled::Stay => {
          self.error = rename.phase.dismiss();
          return settled;
        }
      }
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
      Settled::Close => self.overlays.popover = None,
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

  fn settle_batch(&mut self) {
    if self.batch.is_empty() {
      return;
    }

    let visible = self.visible();

    self.batch.retain(|thread| visible.contains(&thread));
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
      .overlays
      .dialog
      .as_ref()
      .is_none_or(|dialog| dialog.stands(self))
    {
      return;
    }

    if let Some(Dialog::Commit(CommitDialog {
      message, thread, ..
    })) = self.overlays.dialog.take()
      && Dialog::edited(&message)
      && self.model.threads().contains_key(&thread)
    {
      self.commit_messages.insert(thread, message);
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
      self.overlays.popover = None;
    }
  }

  fn settle_rename(&mut self) {
    if self
      .renaming
      .as_ref()
      .is_some_and(|rename| !rename.stands(self))
    {
      self.renaming = None;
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

  fn settle_toggle(&mut self, key: &SettingKey, value: Option<&SettingValue>) {
    let list = value.and_then(SettingValue::list).unwrap_or_default();

    if self.toggled.get(key).is_some_and(|toggled| toggled == list) {
      self.toggled.remove(key);
    }
  }

  pub(crate) fn setup(&mut self, waker: Waker) {
    self.thumbnails = Thumbnails::new(waker.clone());

    if let Some(Modal::Viewer(Viewer {
      player: Some(player),
      ..
    })) = self.overlays.modal()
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

    if cfg!(target_arch = "wasm32") || std::env::var_os("MIKAGE_DEMO").is_some()
    {
      self.mode = Mode::Demo;
    }

    #[cfg(not(target_arch = "wasm32"))]
    match Preferences::path() {
      Ok(path) => self.restore(path),
      Err(error) => self.error = Some(error.to_string()),
    }

    #[cfg(not(target_arch = "wasm32"))]
    match Keymap::path() {
      Ok(path) => self.restore_keymap(path),
      Err(error) => self.error = Some(error.to_string()),
    }

    self.connection = Connection::Booting(Boot::Connecting);
    self.launched = self.clock.now();

    let outbox = self.outbox();

    #[cfg(target_arch = "wasm32")]
    Demo::start(outbox);

    #[cfg(not(target_arch = "wasm32"))]
    if self.mode == Mode::Demo {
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

      #[cfg(target_os = "macos")]
      {
        let (version, waker) = (self.version, self.waker.clone());

        self.updater = self.upgrade(|| {
          Upgrade::start(version, waker?)
            .map(|upgrade| Box::new(upgrade) as Box<dyn Updater>)
        });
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
    self.overlays.popover = None;
    self.linked = None;
    self.context_hint.reset();

    if self.composed().is_empty() {
      self.drafts.remove(&self.draft_key(self.selection));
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
  fn shrink(&mut self, at: Selection, attachment: Attachment) -> Attachment {
    let Some(attachments) = &self.attachments else {
      return attachment;
    };

    let Some(shrunk) = Shrunk::read(&attachment, Attachment::IMAGE) else {
      return attachment;
    };

    let staged = self.draft_in(at).attachments.iter().find(|staged| {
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
    let form = SnoozeForm::new(threads, self.clock.now(), self.clock.offset);

    self.open_dialog(Dialog::Snooze(form), tx);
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
        self.visit(Command::OpenScratch);
      }
    }
  }

  pub(crate) fn start_side_chat(&mut self, question: &str) {
    let Some(thread) = self.thread() else {
      return;
    };

    let Some(text) = self.worded(question) else {
      return;
    };

    let started = self.run(Command::StartSideChat {
      attachments: self.composed().attachments.clone(),
      text,
      thread,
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
    if let Some(Modal::Viewer(viewer)) = self.overlays.modal_mut() {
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

  pub(crate) fn submit(&mut self, at: Selection, alternate: bool, tx: &mut Tx) {
    if !self.sendable(at) {
      return;
    }

    let text = self.draft_in(at).text.text.trim().to_owned();

    if let Some(thread) = at.thread()
      && let Some(run) = self.edited(thread)
    {
      self.update_queued(thread, run, &text);
      return;
    }

    if let Some(approval) = self.answering(at) {
      let answered = self.run(Command::Resolve {
        approval,
        response: ApprovalResponse::Answered { text },
      });

      if answered {
        self.draft_in_mut(at).text = TextEdit::default();
      }

      return;
    }

    if let Some((builtin, argument)) = Builtin::parse(at, &text, self) {
      builtin.run(at, argument, self, tx);
      return;
    }

    let text = if at == Selection::Automations {
      AutomationDraft::setup(&text, &self.active(at), &self.options(at).1)
    } else {
      self.draft_in(at).review.prompt(&text)
    };

    let prompt = Prompt {
      attachments: self.draft_in(at).attachments.clone(),
      fresh: self.fresh(at),
      text,
    };

    let running = at
      .thread()
      .and_then(|thread| self.running(thread))
      .is_some();

    let steer = running && self.follow_up(at, alternate) == FollowUp::Steer;

    if !self.send(at, prompt, steer) {
      return;
    }

    self.skipped.extend(
      at.thread()
        .and_then(|thread| self.model.suggestion(thread))
        .map(|(run, _)| run),
    );

    let draft = self.draft_in_mut(at);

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
    if let Some(dialog) = self
      .overlays
      .form_mut::<CommitDialog>()
      .filter(|dialog| dialog.ready())
    {
      dialog.publish = publish;
      self.submit_dialog();
    }
  }

  pub(crate) fn submit_dialog(&mut self) {
    let Some(mut dialog) = self.overlays.dialog.take() else {
      return;
    };

    if self.submit_form(&mut dialog) != Settled::Close {
      self.overlays.dialog = Some(dialog);
    }
  }

  fn submit_form(&mut self, form: &mut impl Form) -> Settled {
    let submission = form.submission(self);

    let Some(phase) = form.phase_mut().filter(|phase| phase.editable()) else {
      return Settled::Stay;
    };

    let submission = match submission {
      Ok(submission) => submission,
      Err(refusal) => {
        *phase = FormPhase::Refused(refusal);
        return Settled::Stay;
      }
    };

    let sent = match submission {
      Submission::Command(command) => {
        self.run(command.clone()).then(|| command.into())
      }
      Submission::Nothing => {
        *phase = FormPhase::Editing;
        return Settled::Close;
      }
      Submission::Snooze { threads, until } => {
        self.send_bulk(Bulk::Snooze, &threads, Some(until))
      }
      Submission::Visit(command) => {
        self.visit(command.clone()).then(|| command.into())
      }
    };

    *phase = sent.map_or(FormPhase::Editing, FormPhase::Sent);

    Settled::Stay
  }

  pub(crate) fn suggestion(&self) -> Option<(RunId, &str)> {
    let thread = self.thread()?;

    let draft = self.composed();

    let writable = !self.offline()
      && self.editing(self.selection).is_none()
      && self.pending(thread).is_none();

    let empty = !draft.has_message()
      && draft.text.text.is_empty()
      && !self.fresh(self.selection);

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
    let (Some(attachments), Some(saved), None) =
      (&self.attachments, &self.drafts_saved, &self.error)
    else {
      return;
    };

    let swept = attachments.sweep(now, || {
      let current = Drafts::of(self);

      let saved = Drafts::load(saved.path(), &current)?;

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

  pub(crate) fn switch_blocked(&self, thread: ThreadId) -> Option<String> {
    let refused = self.model.switchable(thread).err()?;

    Some(Self::refusal(&refused))
  }

  pub(crate) fn switch_model(
    &mut self,
    at: Selection,
    name: &str,
    tx: &mut Tx,
  ) -> bool {
    if self.refuses_choices(at) {
      return false;
    }

    let picker = Picker {
      search: TextEdit::new(name),
      ..Picker::new(at)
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

    self.choose_model(at, harness, option, value)
  }

  pub(crate) fn switchable(&self, at: Selection) -> bool {
    at != Selection::Automations
      && self.answering(at).is_none()
      && self.editing(at).is_none()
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
      Rail::Active | Rail::Favorites => self.active(picker.at),
    }
  }

  fn take(&mut self, at: Selection, attachment: Attachment) -> bool {
    let staged = &self.draft_in(at).attachments;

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
        self.attach(at, [attachment]);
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
    self.selection.thread()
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
      .filter_map(|(_, run)| run.started.map(i64::from))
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
    let mut list = self
      .toggled
      .get(&key)
      .map_or_else(|| self.model.settings().list(&key), Vec::as_slice)
      .to_vec();

    if let Some(index) = list.iter().position(|listed| *listed == model) {
      list.remove(index);
    } else {
      list.push(model);
    }

    let sent = self.configure_settings(vec![mikage_protocol::Change {
      key: key.clone(),
      scope: mikage_protocol::Scope::Global,
      value: (!list.is_empty()).then(|| list.clone().into()),
    }]);

    if sent {
      self.toggled.insert(key, list);
    }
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
    if let Some(picker) = self.picker() {
      tx.focus(self.field(picker.at), false);
      self.overlays.popover = None;
      return;
    }

    self.open_picker(Picker::new(self.selection), tx);
  }

  pub(crate) fn toggle_sidebar(&mut self) {
    match &mut self.frame {
      Frame::Narrow { sheet, .. } => *sheet = sheet.toggle(),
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
      self.overlays.dialog =
        Some(Dialog::Confirm(Confirm::DeleteThreads(targets)));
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

  pub(crate) fn unsaved(&self, at: Selection) -> Vec<mikage_protocol::Change> {
    if at.thread().is_some() {
      return Vec::new();
    }

    let settings = self.model.settings();

    let harness = self.active(at);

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
      (
        DraftKey::Answer(_)
        | DraftKey::Automation
        | DraftKey::Hero
        | DraftKey::Queued(_)
        | DraftKey::Thread(_),
        _,
      ) => prompt,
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

  fn update_queued(&mut self, thread: ThreadId, run: RunId, text: &str) {
    let Some(text) = self.worded(text) else {
      return;
    };

    let updated = self.run(Command::EditRun {
      attachments: self.draft_in(Selection::Thread(thread)).attachments.clone(),
      run,
      text,
    });

    if updated {
      self.cancel_edit(thread);
    }
  }

  pub(crate) fn updated(&mut self, tx: &mut Tx) -> bool {
    let Some(updater) = &mut self.updater else {
      return false;
    };

    let next = match updater.poll() {
      Some(next) => next,
      None if self.updates.installing() => Updates::Checked,
      None => self.updates.clone(),
    };

    if updater.leaving() {
      tx.quit();
    }

    let changed = next != self.updates;

    self.updates = next;

    changed
  }

  #[cfg(any(target_os = "macos", test))]
  pub(crate) fn upgrade(
    &self,
    start: impl FnOnce() -> Option<Box<dyn Updater>>,
  ) -> Option<Box<dyn Updater>> {
    if self.install != Install::Direct || self.mode != Mode::Live {
      return None;
    }

    start()
  }

  pub(crate) fn usage_mut(&mut self) -> Option<&mut UsageView> {
    match self.overlays.modal_mut() {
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

  pub(crate) fn visit(&mut self, command: Command) -> bool {
    self.request(Request::Visit {
      command,
      from: self.selection,
    })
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

  fn worded(&mut self, text: &str) -> Option<PromptText> {
    text
      .parse()
      .map_err(|error| self.error = Some(Self::unsent_notice(&error)))
      .ok()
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

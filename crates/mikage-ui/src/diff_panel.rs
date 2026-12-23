use super::*;

pub(crate) struct DiffPanel {
  asked: Option<String>,
  pub(crate) error: Option<String>,
  pub(crate) expanded: BTreeSet<String>,
  pub(crate) fetched: Option<DiffOptions>,
  files: Vec<diff::FileDiff>,
  pub(crate) maximized: bool,
  pub(crate) options: DiffOptions,
  pub(crate) pending: Option<ThreadId>,
  pub(crate) shown: Option<(ThreadId, Scope)>,
  pub(crate) state: DiffState,
  pub(crate) tab: Visibility,
  pub(crate) target: Option<ReviewCommentId>,
  test_files: Visibility,
  pub(crate) thread: Option<ThreadId>,
  pub(crate) tree: TreeModel<FileNode<FileStatus>>,
}

impl Default for DiffPanel {
  fn default() -> Self {
    let mut panel = Self {
      asked: None,
      error: None,
      expanded: BTreeSet::new(),
      fetched: None,
      files: Vec::new(),
      maximized: false,
      options: DiffOptions::default(),
      pending: None,
      shown: None,
      state: DiffState::default(),
      tab: Visibility::Shown,
      target: None,
      test_files: Visibility::Shown,
      thread: None,
      tree: TreeModel::new().key(Self::TREE),
    };

    panel.configure(&Preferences::default());

    panel
  }
}

impl DiffPanel {
  pub(crate) const TREE: &'static str = "inspector-tree-files";

  pub(crate) fn ask(&mut self, thread: ThreadId, path: Option<String>) {
    self.enter(thread);

    let Some(path) = path else {
      return;
    };

    self.expanded.insert(path.clone());

    if self.asked.as_ref() != Some(&path) {
      self.asked = Some(path);
      self.present();
    }
  }

  pub(crate) fn collapsed(&self) -> bool {
    (0..self.state.files().len()).all(|file| self.state.collapsed(file))
  }

  pub(crate) fn configure(&mut self, preferences: &Preferences) {
    self.options.ignore_whitespace = preferences.ignore_whitespace;

    self.state.set_mode(if preferences.split {
      DiffMode::Split
    } else {
      DiffMode::Unified
    });

    self.state.set_wrap(preferences.wrap);

    if self.test_files != preferences.test_files {
      self.test_files = preferences.test_files;
      self.present();
    }
  }

  fn enter(&mut self, thread: ThreadId) {
    if self.thread != Some(thread) {
      self.asked = None;
      self.expanded.clear();
      self.thread = Some(thread);
      self.tree.clear();
    }
  }

  pub(crate) fn files(&self) -> &[diff::FileDiff] {
    &self.files
  }

  pub(crate) fn folders(&self) -> Vec<String> {
    self
      .tree
      .children(None)
      .flat_map(|id| self.tree.subtree(id))
      .filter(|node| node.dir)
      .map(|node| node.path.clone())
      .collect()
  }

  fn hides(&self, path: &str) -> bool {
    self.test_files == Visibility::Hidden
      && self.asked.as_deref() != Some(path)
      && FileKind::of(path).test()
  }

  pub(crate) fn holds(&self, comment: ReviewCommentId) -> bool {
    self.note(comment).is_some()
  }

  pub(crate) fn jump(&mut self, path: &str, tx: &mut Tx) {
    let Some(file) = self.state.file_index(path) else {
      return;
    };

    let path = self.paths().nth(file);

    self.expanded.extend(path);

    self.sync();

    self.state.scroll_to_file(file, tx);
  }

  fn lines(file: &diff::FileDiff) -> impl Iterator<Item = (LineRef, &str)> {
    file
      .hunks
      .iter()
      .flat_map(|hunk| &hunk.lines)
      .filter_map(|line| {
        let at = match line.kind {
          LineKind::Added | LineKind::Context => {
            LineRef::new(diff::Side::New, line.new?)
          }
          LineKind::Removed => LineRef::new(diff::Side::Old, line.old?),
        };

        Some((at, line.text.as_str()))
      })
  }

  pub(crate) fn load(
    &mut self,
    thread: ThreadId,
    options: &DiffOptions,
    files: Result<&[FileDiff], &str>,
  ) {
    if *options != self.options || self.pending != Some(thread) {
      return;
    }

    let (files, error) = match files {
      Ok(files) => (files, None),
      Err(error) => (&[][..], Some(error.to_owned())),
    };

    self.show(thread, options.scope.into(), files);

    self.error = error;

    self.fetched = Some(options.clone());
  }

  pub(crate) fn loading(&self, thread: ThreadId) -> bool {
    self.pending == Some(thread)
      && (self.thread != Some(thread)
        || self.fetched.as_ref() != Some(&self.options))
  }

  fn note(&self, comment: ReviewCommentId) -> Option<&Annotation> {
    let id = comment.to_string();

    self.state.annotations().iter().find(|note| note.id == id)
  }

  fn paths(&self) -> impl Iterator<Item = String> {
    self.state.files().iter().map(|file| file.path().to_owned())
  }

  pub(crate) fn place(&mut self, thread: ThreadId, review: &mut Review) {
    let (annotations, selection) = match self.shown {
      Some((shown, scope)) if shown == thread => {
        review.place(self.state.files(), Some(scope))
      }
      _ => (Vec::new(), None),
    };

    self.state.set_annotations(annotations);

    self.state.set_selection(selection);
  }

  fn plant(&mut self) {
    let closed = self
      .folders()
      .into_iter()
      .filter(|folder| !self.tree.is_expanded(folder))
      .collect::<Vec<String>>();

    self.tree = FileTree::new().key(Self::TREE).build(
      self
        .state
        .files()
        .iter()
        .map(|file| (file.path(), file.status)),
    );

    self.tree.expand_all();

    for folder in closed {
      self.tree.set_expanded(&folder, false);
    }
  }

  fn present(&mut self) {
    self.state.set_files(
      self
        .files
        .iter()
        .filter(|file| !self.hides(file.path()))
        .cloned()
        .collect(),
    );

    self.sync();

    self.plant();
  }

  pub(crate) fn request(&mut self, thread: ThreadId, options: DiffOptions) {
    self.options = options;

    self.pending = Some(thread);
  }

  pub(crate) fn reveal(&mut self, comment: ReviewCommentId, tx: &mut Tx) {
    let Some(note) = self.note(comment).cloned() else {
      return;
    };

    self.unfold(comment);

    self.state.scroll_to_line(note.file, note.at, tx);
  }

  pub(crate) fn seek(&mut self, hit: &Hit, tx: &mut Tx) {
    let found =
      self
        .state
        .files()
        .iter()
        .enumerate()
        .find_map(|(index, file)| {
          Self::lines(file)
            .find(|(at, _)| Self::site(index, *at) == hit.spot.site)
            .map(|(at, _)| (index, at))
        });

    let Some((file, at)) = found else {
      return;
    };

    self.expanded.extend(hit.opens.iter().cloned());

    self.sync();

    self.state.scroll_to_line(file, at, tx);
  }

  pub(crate) fn show(
    &mut self,
    thread: ThreadId,
    scope: Scope,
    files: &[FileDiff],
  ) {
    self.enter(thread);

    self.error = None;

    self.fetched = None;

    self.pending = None;

    self.shown = Some((thread, scope));

    self.files = files
      .iter()
      .flat_map(|file| {
        let files = diff::parse(&file.patch);

        if files.is_empty() {
          diff::parse(&format!("diff --git a/{0} b/{0}", file.path))
        } else {
          files
        }
      })
      .collect();

    self.present();
  }

  pub(crate) fn site(file: usize, at: LineRef) -> String {
    let side = match at.side {
      diff::Side::New => '+',
      diff::Side::Old => '-',
    };

    format!("change-{file}/{side}{}", at.line)
  }

  pub(crate) fn sites(&self) -> Vec<Site> {
    self
      .state
      .files()
      .iter()
      .enumerate()
      .flat_map(|(index, file)| {
        Self::lines(file).map(move |(at, text)| {
          Site::text(Self::site(index, at), text, vec![file.path().to_owned()])
        })
      })
      .collect()
  }

  fn sync(&mut self) {
    let paths = self.paths().collect::<Vec<String>>();

    for (file, path) in paths.iter().enumerate() {
      self
        .state
        .set_collapsed(file, !self.expanded.contains(path));
    }
  }

  pub(crate) fn tests(&self) -> usize {
    self
      .files
      .iter()
      .filter(|file| FileKind::of(file.path()).test())
      .count()
  }

  pub(crate) fn toggle(&mut self, file: usize) {
    let Some(path) = self.paths().nth(file) else {
      return;
    };

    if !self.expanded.remove(&path) {
      self.expanded.insert(path);
    }

    self.sync();
  }

  pub(crate) fn toggle_all(&mut self) {
    self.expanded = if self.collapsed() {
      self.paths().collect()
    } else {
      BTreeSet::new()
    };

    self.sync();
  }

  pub(crate) fn toggle_folders(&mut self) {
    if self.unfolded() {
      self.tree.collapse_all();
    } else {
      self.tree.expand_all();
    }
  }

  pub(crate) fn unfold(&mut self, comment: ReviewCommentId) {
    let path = self
      .note(comment)
      .and_then(|note| self.paths().nth(note.file));

    self.expanded.extend(path);

    self.sync();
  }

  pub(crate) fn unfolded(&self) -> bool {
    self
      .folders()
      .iter()
      .all(|folder| self.tree.is_expanded(folder))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn collapsed(panel: &DiffPanel) -> Vec<bool> {
    (0..panel.state.files().len())
      .map(|file| panel.state.collapsed(file))
      .collect()
  }

  fn file(path: &str) -> FileDiff {
    FileDiff {
      additions: 1,
      deletions: 0,
      patch: format!(
        "diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -0,0 +1 @@\n+bar\n"
      ),
      path: path.into(),
      truncated: false,
    }
  }

  #[test]
  fn load() {
    let mut panel = DiffPanel::default();

    let thread = ThreadId::generate();

    let options = panel.options.clone();

    panel.load(thread, &options, Ok(&[file("foo")]));

    assert_eq!(collapsed(&panel), Vec::<bool>::new());

    panel.request(thread, options.clone());

    assert!(panel.loading(thread));

    panel.load(thread, &options, Ok(&[file("foo"), file("bar")]));

    assert_eq!(collapsed(&panel), [true, true]);

    assert!(!panel.loading(thread));

    panel.toggle(1);

    panel.request(thread, options.clone());

    assert!(!panel.loading(thread));

    panel.load(thread, &options, Ok(&[file("bar"), file("baz")]));

    assert_eq!(collapsed(&panel), [false, true]);

    let other = ThreadId::generate();

    panel.request(other, options.clone());

    assert!(panel.loading(other));

    panel.load(thread, &options, Ok(&[file("foo")]));

    panel.load(other, &DiffOptions::default(), Ok(&[file("foo")]));

    panel.load(other, &options, Ok(&[file("bar")]));

    assert_eq!(collapsed(&panel), [true]);

    panel.request(other, DiffOptions::default());

    assert!(panel.loading(other));

    panel.load(other, &DiffOptions::default(), Err("foo"));

    assert_eq!(panel.error.as_deref(), Some("foo"));

    assert_eq!(collapsed(&panel), Vec::<bool>::new());

    panel.show(other, Scope::Changes, &[file("foo")]);

    assert_eq!(panel.error, None);
  }

  #[test]
  fn show_empty_patch() {
    let mut panel = DiffPanel::default();

    panel.show(
      ThreadId::generate(),
      Scope::Changes,
      &[FileDiff {
        patch: String::new(),
        truncated: true,
        ..file("foo")
      }],
    );

    assert_eq!(panel.paths().collect::<Vec<String>>(), ["foo"]);
  }

  #[test]
  fn test_files() {
    let mut panel = DiffPanel::default();

    let thread = ThreadId::generate();

    let paths = |panel: &DiffPanel| panel.paths().collect::<Vec<String>>();

    panel.show(
      thread,
      Scope::Changes,
      &[file("foo"), file("foo.test.ts"), file("bar_test.go")],
    );

    panel.configure(&Preferences {
      test_files: Visibility::Hidden,
      ..Preferences::default()
    });

    assert_eq!(paths(&panel), ["foo"]);

    assert_eq!(panel.tests(), 2);

    panel.ask(thread, Some("bar_test.go".into()));

    assert_eq!(paths(&panel), ["foo", "bar_test.go"]);

    panel.show(thread, Scope::Changes, &[file("foo.test.ts")]);

    assert_eq!(paths(&panel), Vec::<String>::new());
  }

  #[test]
  fn toggle_all() {
    let mut panel = DiffPanel::default();

    panel.show(
      ThreadId::generate(),
      Scope::Changes,
      &[file("foo"), file("bar")],
    );

    panel.toggle_all();

    assert_eq!(collapsed(&panel), [false, false]);

    panel.toggle(0);

    assert_eq!(collapsed(&panel), [true, false]);

    panel.toggle_all();

    assert_eq!(collapsed(&panel), [true, true]);
  }
}

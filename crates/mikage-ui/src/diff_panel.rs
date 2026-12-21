use super::*;

pub(crate) struct DiffPanel {
  pub(crate) default: Scope,
  pub(crate) error: Option<String>,
  pub(crate) expanded: BTreeSet<String>,
  pub(crate) fetched: Option<DiffOptions>,
  pub(crate) maximized: bool,
  pub(crate) options: DiffOptions,
  pub(crate) pending: Option<ThreadId>,
  pub(crate) scopes: BTreeMap<ThreadId, Scope>,
  pub(crate) state: DiffState,
  pub(crate) tab: Visibility,
  pub(crate) thread: Option<ThreadId>,
}

impl Default for DiffPanel {
  fn default() -> Self {
    let mut state = DiffState::default();

    state.set_wrap(true);

    Self {
      default: Scope::default(),
      error: None,
      expanded: BTreeSet::new(),
      fetched: None,
      maximized: false,
      options: DiffOptions {
        ignore_whitespace: true,
        ..DiffOptions::default()
      },
      pending: None,
      scopes: BTreeMap::new(),
      state,
      tab: Visibility::Shown,
      thread: None,
    }
  }
}

impl DiffPanel {
  pub(crate) fn collapsed(&self) -> bool {
    (0..self.state.files().len()).all(|file| self.state.collapsed(file))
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

    self.show(thread, files);

    self.error = error;

    self.fetched = Some(options.clone());
  }

  pub(crate) fn loading(&self, thread: ThreadId) -> bool {
    self.pending == Some(thread)
      && (self.thread != Some(thread)
        || self.fetched.as_ref() != Some(&self.options))
  }

  fn paths(&self) -> impl Iterator<Item = String> {
    self.state.files().iter().map(|file| file.path().to_owned())
  }

  pub(crate) fn pick(&mut self, thread: ThreadId, scope: Scope) {
    self.scopes.insert(thread, scope);

    if scope.remembered() {
      self.default = scope;
    }
  }

  pub(crate) fn request(&mut self, thread: ThreadId, options: DiffOptions) {
    self.options = options;

    self.pending = Some(thread);
  }

  pub(crate) fn scope(&self, thread: ThreadId) -> Scope {
    self.scopes.get(&thread).copied().unwrap_or(self.default)
  }

  pub(crate) fn show(&mut self, thread: ThreadId, files: &[FileDiff]) {
    if self.thread != Some(thread) {
      self.expanded.clear();
      self.thread = Some(thread);
    }

    self.error = None;

    self.fetched = None;

    self.pending = None;

    self.state.set_files(
      files
        .iter()
        .flat_map(|file| rune_kit::diff::parse(&file.patch))
        .collect(),
    );

    self.sync();
  }

  fn sync(&mut self) {
    let paths = self.paths().collect::<Vec<String>>();

    for (file, path) in paths.iter().enumerate() {
      self
        .state
        .set_collapsed(file, !self.expanded.contains(path));
    }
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

    panel.show(other, &[file("foo")]);

    assert_eq!(panel.error, None);
  }

  #[test]
  fn pick() {
    let mut panel = DiffPanel::default();

    let thread = ThreadId::generate();

    let other = ThreadId::generate();

    let run = RunId::generate();

    panel.pick(thread, Scope::Turn { run });

    assert_eq!(panel.scope(thread), Scope::Turn { run });

    assert_eq!(panel.scope(other), Scope::Changes);

    panel.pick(thread, Scope::Latest);

    assert_eq!(panel.scope(other), Scope::Latest);
  }

  #[test]
  fn toggle_all() {
    let mut panel = DiffPanel::default();

    panel.show(ThreadId::generate(), &[file("foo"), file("bar")]);

    panel.toggle_all();

    assert_eq!(collapsed(&panel), [false, false]);

    panel.toggle(0);

    assert_eq!(collapsed(&panel), [true, false]);

    panel.toggle_all();

    assert_eq!(collapsed(&panel), [true, true]);
  }
}

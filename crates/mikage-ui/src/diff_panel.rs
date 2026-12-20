use super::*;

pub(crate) struct DiffPanel {
  pub(crate) expanded: BTreeSet<String>,
  pub(crate) maximized: bool,
  pub(crate) options: DiffOptions,
  pub(crate) state: DiffState,
  pub(crate) thread: Option<ThreadId>,
}

impl Default for DiffPanel {
  fn default() -> Self {
    let mut state = DiffState::default();

    state.set_wrap(true);

    Self {
      expanded: BTreeSet::new(),
      maximized: false,
      options: DiffOptions {
        ignore_whitespace: true,
        ..DiffOptions::default()
      },
      state,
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
    files: &[FileDiff],
  ) {
    if *options != self.options {
      return;
    }

    if self.thread != Some(thread) {
      self.expanded.clear();
      self.thread = Some(thread);
    }

    self.state.set_files(
      files
        .iter()
        .flat_map(|file| rune_kit::diff::parse(&file.patch))
        .collect(),
    );

    self.sync();
  }

  fn paths(&self) -> impl Iterator<Item = String> {
    self.state.files().iter().map(|file| file.path().to_owned())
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
    }
  }

  #[test]
  fn load() {
    let mut panel = DiffPanel::default();

    let thread = ThreadId::generate();

    let options = panel.options.clone();

    panel.load(thread, &options, &[file("foo"), file("bar")]);

    assert_eq!(collapsed(&panel), [true, true]);

    panel.toggle(1);

    panel.load(thread, &options, &[file("bar"), file("baz")]);

    assert_eq!(collapsed(&panel), [false, true]);

    panel.load(ThreadId::generate(), &options, &[file("bar")]);

    assert_eq!(collapsed(&panel), [true]);

    panel.load(thread, &DiffOptions::default(), &[file("foo")]);

    assert_eq!(collapsed(&panel), [true]);
  }

  #[test]
  fn toggle_all() {
    let mut panel = DiffPanel::default();

    let options = panel.options.clone();

    panel.load(ThreadId::generate(), &options, &[file("foo"), file("bar")]);

    panel.toggle_all();

    assert_eq!(collapsed(&panel), [false, false]);

    panel.toggle(0);

    assert_eq!(collapsed(&panel), [true, false]);

    panel.toggle_all();

    assert_eq!(collapsed(&panel), [true, true]);
  }
}

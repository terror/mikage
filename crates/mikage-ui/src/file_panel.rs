use super::*;

pub(crate) struct FilePanel {
  pub(crate) body: FileBody,
  line: Option<u32>,
  pub(crate) path: String,
  pub(crate) rendered: bool,
  seek: Option<u32>,
  pub(crate) size: u64,
  pub(crate) state: DiffState,
  pub(crate) thread: Option<ThreadId>,
}

impl Default for FilePanel {
  fn default() -> Self {
    let mut state = DiffState::default();

    state.set_mode(DiffMode::Split);

    let mut panel = Self {
      body: FileBody::Loading,
      line: None,
      path: String::new(),
      rendered: false,
      seek: None,
      size: 0,
      state,
      thread: None,
    };

    panel.configure(&Preferences::default());

    panel
  }
}

impl FilePanel {
  const MARKDOWN: [&'static str; 5] = ["md", "mdx", "markdown", "mdown", "mkd"];

  fn at(&self, line: u32) -> LineRef {
    let last = u32::try_from(self.lines()).unwrap_or(u32::MAX);

    LineRef::new(diff::Side::New, line.clamp(1, last.max(1)))
  }

  pub(crate) fn close(&mut self) {
    self.thread = None;

    self.state.set_files(Vec::new());
  }

  pub(crate) fn configure(&mut self, preferences: &Preferences) {
    self.state.set_wrap(preferences.wrap);
  }

  pub(crate) fn fail(&mut self, error: &str) {
    self.body = FileBody::Failed(error.into());

    self.state.set_files(Vec::new());
  }

  pub(crate) fn go(&mut self, line: u32) {
    self.rendered = false;

    self.seek = Some(line);
  }

  pub(crate) fn holds(&self, comment: ReviewCommentId) -> bool {
    let id = comment.to_string();

    self.lined() && self.state.annotations().iter().any(|note| note.id == id)
  }

  pub(crate) fn lined(&self) -> bool {
    matches!(self.body, FileBody::Text { .. })
      && self.lines() > 0
      && !self.previewed()
  }

  pub(crate) fn lines(&self) -> usize {
    self
      .state
      .files()
      .first()
      .map_or(0, diff::FileDiff::additions)
  }

  pub(crate) fn load(&mut self, contents: FileContents, size: u64) {
    let (body, text) = match contents {
      FileContents::Binary => (FileBody::Binary, None),
      FileContents::Text { text, truncated } => {
        (FileBody::Text { truncated }, Some(text))
      }
    };

    if self.text() != text.as_deref() {
      self.state.set_files(
        text
          .iter()
          .map(|text| {
            diff::FileDiff::between(None, Some(self.path.clone()), "", text)
          })
          .collect(),
      );
    }

    self.body = body;

    self.size = size;
  }

  pub(crate) fn mark(&mut self, line: Option<u32>) {
    self.line = line;

    self.seek = None;

    if let Some(line) = line {
      self.go(line);
    }
  }

  pub(crate) fn markdown(&self) -> bool {
    Utf8Path::new(&self.path)
      .extension()
      .is_some_and(|extension| {
        Self::MARKDOWN.contains(&extension.to_lowercase().as_str())
      })
  }

  pub(crate) fn name(&self) -> &str {
    Utf8Path::new(&self.path).file_name().unwrap_or(&self.path)
  }

  pub(crate) fn open(&mut self, thread: ThreadId, path: String) {
    if self.shows(thread, &path) && !matches!(self.body, FileBody::Failed(_)) {
      return;
    }

    self.body = FileBody::Loading;

    self.path = path;

    self.size = 0;

    self.state.set_files(Vec::new());

    self.thread = Some(thread);
  }

  pub(crate) fn place(&mut self, review: &mut Review) {
    let (annotations, selection) = review.place(self.state.files(), None);

    let marked = self
      .line
      .filter(|_| self.lines() > 0)
      .map(|line| LineRange::line(0, self.at(line)));

    self.state.set_annotations(annotations);

    self.state.set_selection(selection.or(marked));
  }

  pub(crate) fn previewed(&self) -> bool {
    self.rendered && self.markdown()
  }

  pub(crate) fn seek(&mut self, tx: &mut Tx) {
    if self.lined()
      && let Some(line) = self.seek.take()
    {
      self.state.scroll_to_line(0, self.at(line), tx);
    }
  }

  pub(crate) fn shows(&self, thread: ThreadId, path: &str) -> bool {
    self.thread == Some(thread) && self.path == path
  }

  pub(crate) fn text(&self) -> Option<&str> {
    self.state.files().first()?.text(diff::Side::New)
  }

  pub(crate) fn top(&self) -> Option<u32> {
    if !self.lined() {
      return None;
    }

    self
      .state
      .visible_rows()
      .find_map(|row| self.state.row_meta(row)?.new_line)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn load() {
    let mut panel = FilePanel::default();

    let thread = ThreadId::generate();

    panel.open(thread, "foo.md".into());

    assert!(panel.shows(thread, "foo.md"));

    assert!(panel.markdown());

    assert!(!panel.lined());

    panel.load(
      FileContents::Text {
        text: "foo\nbar\n".into(),
        truncated: true,
      },
      9,
    );

    assert_eq!(panel.body, FileBody::Text { truncated: true });

    assert_eq!((panel.lines(), panel.size), (2, 9));

    assert_eq!(panel.text(), Some("foo\nbar\n"));

    assert_eq!(panel.state.single_column(0), Some(diff::Side::New));

    panel.mark(Some(7));

    panel.place(&mut Review::default());

    assert_eq!(
      panel.state.selection(),
      Some(LineRange::line(0, LineRef::new(diff::Side::New, 2))),
    );

    panel.rendered = true;

    assert!(!panel.lined());

    panel.load(FileContents::Binary, 1);

    assert_eq!(panel.body, FileBody::Binary);

    assert_eq!(panel.text(), None);

    panel.fail("foo");

    assert_eq!(panel.body, FileBody::Failed("foo".into()));

    panel.close();

    assert!(!panel.shows(thread, "foo.md"));
  }
}

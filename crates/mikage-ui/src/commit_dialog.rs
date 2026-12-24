use super::*;

#[derive(Debug)]
pub(crate) struct CommitDialog {
  pub(crate) branch: Option<String>,
  pub(crate) excluded: BTreeSet<String>,
  pub(crate) files: Listing<Vec<FileChange>>,
  pub(crate) message: TextEdit,
  pub(crate) phase: FormPhase,
  pub(crate) publish: Publish,
  pub(crate) thread: ThreadId,
}

impl CommitDialog {
  pub(crate) const FIELD: &'static str = "commit-message";

  pub(crate) fn chosen(&self) -> Option<Vec<String>> {
    if self.excluded.is_empty() {
      return None;
    }

    Some(self.selected().map(|file| file.path.clone()).collect())
  }

  pub(crate) fn load(&mut self, files: Option<&[FileDiff]>) {
    self.files = match files {
      Some(files) => {
        Listing::Ready(files.iter().map(FileDiff::change).collect())
      }
      None => Listing::Failed,
    };

    let listed = self
      .files
      .ready()
      .into_iter()
      .flatten()
      .map(|file| &file.path)
      .collect::<BTreeSet<&String>>();

    self.excluded.retain(|path| listed.contains(path));
  }

  pub(crate) fn message_mut(&mut self) -> Option<&mut TextEdit> {
    self.phase.editable().then_some(&mut self.message)
  }

  pub(crate) fn new(branch: Option<String>, thread: ThreadId) -> Self {
    Self {
      branch,
      excluded: BTreeSet::new(),
      files: Listing::Loading,
      message: TextEdit::default(),
      phase: FormPhase::Editing,
      publish: Publish::Commit,
      thread,
    }
  }

  pub(crate) fn options() -> DiffOptions {
    DiffOptions {
      base: None,
      ignore_whitespace: false,
      scope: DiffScope::Uncommitted,
    }
  }

  pub(crate) fn ready(&self) -> bool {
    self.phase.editable() && self.selected().next().is_some()
  }

  pub(crate) fn selected(&self) -> impl Iterator<Item = &FileChange> {
    self
      .files
      .ready()
      .into_iter()
      .flatten()
      .filter(|file| !self.excluded.contains(&file.path))
  }

  pub(crate) fn submission(&self) -> Result<Submission, String> {
    let branch = self
      .branch
      .as_deref()
      .map(str::parse::<BranchName>)
      .transpose()
      .map_err(|error| error.to_string())?;

    Ok(Submission::Command(Command::Commit {
      branch,
      files: self.chosen(),
      message: Some(self.message.text.clone())
        .filter(|message| !message.trim().is_empty()),
      publish: self.publish,
      thread: self.thread,
    }))
  }

  pub(crate) fn toggle(&mut self, path: &str) {
    if !self.excluded.remove(path) {
      self.excluded.insert(path.into());
    }
  }

  pub(crate) fn toggle_all(&mut self) {
    self.excluded = if self.excluded.is_empty() {
      self
        .files
        .ready()
        .into_iter()
        .flatten()
        .map(|file| file.path.clone())
        .collect()
    } else {
      BTreeSet::new()
    };
  }
}

use super::*;

#[derive(Debug)]
pub(crate) struct Rename {
  pub(crate) back: Option<(String, bool)>,
  pub(crate) phase: FormPhase,
  pub(crate) place: Place,
  pub(crate) thread: ThreadId,
  pub(crate) title: TextEdit,
}

impl Rename {
  pub(crate) fn stands(&self, s: &State) -> bool {
    match self.place {
      Place::Header => s.thread() == Some(self.thread),
      Place::Sidebar => s.model.threads().contains_key(&self.thread),
    }
  }
}

impl Form for Rename {
  fn phase_mut(&mut self) -> Option<&mut FormPhase> {
    Some(&mut self.phase)
  }

  fn submission(&self, s: &State) -> Result<Submission, String> {
    let title = self.title.text.trim();

    let unchanged = s
      .model
      .threads()
      .get(&self.thread)
      .is_some_and(|thread| thread.title == title);

    Ok(if unchanged {
      Submission::Nothing
    } else {
      Submission::Command(Command::RenameThread {
        thread: self.thread,
        title: title.into(),
      })
    })
  }
}

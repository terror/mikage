use super::*;

#[derive(Default)]
pub(crate) struct Drawers {
  focused: Option<u32>,
  threads: HashMap<ThreadId, Drawer>,
}

impl Drawers {
  pub(crate) fn entry(&mut self, thread: ThreadId) -> &mut Drawer {
    self.threads.entry(thread).or_default()
  }

  pub(crate) fn focus(&mut self, id: u32, focused: bool) {
    if focused {
      self.focused = Some(id);
    } else {
      self.focused.take_if(|focused| *focused == id);
    }
  }

  pub(crate) fn focused(&self) -> Option<u32> {
    self.focused
  }

  pub(crate) fn forget(&mut self, model: &mikage_protocol::State) {
    self
      .threads
      .retain(|id, _| model.threads().contains_key(id));
  }

  pub(crate) fn get(&self, thread: ThreadId) -> Option<&Drawer> {
    self.threads.get(&thread)
  }

  pub(crate) fn get_mut(&mut self, thread: ThreadId) -> Option<&mut Drawer> {
    self.threads.get_mut(&thread)
  }

  pub(crate) fn jobs(&self) -> usize {
    self.threads.values().map(Drawer::jobs).sum()
  }

  pub(crate) fn measure(&mut self, cell: f32) {
    for drawer in self.threads.values_mut() {
      drawer.measure(cell);
    }
  }

  pub(crate) fn pump(&mut self) -> bool {
    let mut changed = false;

    for drawer in self.threads.values_mut() {
      changed |= drawer.pump();
    }

    changed
  }

  pub(crate) fn retire(&mut self, model: &mikage_protocol::State) -> bool {
    let count = self.threads.len();

    self.threads.retain(|id, _| {
      model.threads().get(id).is_none_or(|thread| {
        thread.is_open()
          || !matches!(thread.worktree.as_std_path().try_exists(), Ok(false))
      })
    });

    self.threads.len() < count
  }

  pub(crate) fn shown(&self, thread: ThreadId) -> Option<&Drawer> {
    self
      .get(thread)
      .filter(|drawer| drawer.visibility == Visibility::Shown)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn retire() {
    let dir = tempfile::tempdir().unwrap();

    let worktree = Utf8Path::from_path(dir.path()).unwrap().join("foo");

    std::fs::create_dir(&worktree).unwrap();

    let mut model = mikage_protocol::State::default();

    let (project, thread) = (ProjectId::generate(), ThreadId::generate());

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
        worktree: worktree.clone(),
      },
    ] {
      model.apply(&event).unwrap();
    }

    let mut drawers = Drawers::default();

    drawers.entry(thread).add(Terminal::canned(1, ""));

    model.apply(&Event::ThreadClosed { id: thread }).unwrap();

    assert!(!drawers.retire(&model));

    assert!(drawers.get(thread).is_some());

    std::fs::remove_dir(&worktree).unwrap();

    model.apply(&Event::ThreadReopened { id: thread }).unwrap();

    assert!(!drawers.retire(&model));

    model.apply(&Event::ThreadClosed { id: thread }).unwrap();

    assert!(drawers.retire(&model));

    assert!(drawers.get(thread).is_none());
  }
}

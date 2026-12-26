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

  pub(crate) fn shown(&self, thread: ThreadId) -> Option<&Drawer> {
    self
      .get(thread)
      .filter(|drawer| drawer.visibility == Visibility::Shown)
  }
}

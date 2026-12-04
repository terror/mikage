use super::*;

pub(crate) struct State {
  pub(crate) capacity: usize,
  pub(crate) closed: bool,
  pub(crate) panes: HashMap<PaneId, Pane>,
}

impl State {
  pub(crate) fn pane(&mut self, id: PaneId) -> &mut Pane {
    self
      .panes
      .entry(id)
      .or_insert_with(|| Pane::new(id, self.capacity))
  }
}

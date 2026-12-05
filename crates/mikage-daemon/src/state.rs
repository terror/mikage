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

  pub(crate) fn watch(&mut self, id: PaneId, have: Option<u64>) -> Cursor {
    match have {
      Some(offset) if self.panes.contains_key(&id) => Cursor::Streaming(offset),
      _ => self.pane(id).wait(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn unknown_panes_are_not_resumed() {
    let mut state = State {
      capacity: 4,
      closed: false,
      panes: HashMap::new(),
    };

    assert_eq!(state.watch(PaneId(1), Some(0)), Cursor::Waiting(0));
    assert_eq!(state.watch(PaneId(1), Some(0)), Cursor::Streaming(0));
    assert_eq!(state.watch(PaneId(1), None), Cursor::Waiting(0));
  }
}
